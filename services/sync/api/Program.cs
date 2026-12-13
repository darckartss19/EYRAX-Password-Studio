using System.Globalization;
using System.Security.Claims;
using System.Threading.RateLimiting;
using Microsoft.AspNetCore.Authentication.JwtBearer;
using Microsoft.AspNetCore.RateLimiting;
using Npgsql;

const int MaxEnvelope = 1048576;
const long MaxRevision = 9007199254740991;
var builder = WebApplication.CreateBuilder(args);
var authority = builder.Configuration["Sync:Authority"];
var audience = builder.Configuration["Sync:Audience"];
var connectionString = builder.Configuration.GetConnectionString("Sync");
var ownerSetting = builder.Configuration["Sync:PrivateOwnerId"];
Guid? privateOwner = null;
if (ownerSetting is not null)
{
    if (!Guid.TryParseExact(ownerSetting, "D", out var configuredOwner) || configuredOwner == Guid.Empty)
        throw new InvalidOperationException("Configure Sync:PrivateOwnerId as a nonempty UUID.");
    privateOwner = configuredOwner;
}
if (!Uri.TryCreate(authority, UriKind.Absolute, out var issuer) || issuer.Scheme != "https"
    || string.IsNullOrWhiteSpace(audience) || string.IsNullOrWhiteSpace(connectionString))
    throw new InvalidOperationException("Configure Sync:Authority (HTTPS), Sync:Audience and ConnectionStrings:Sync.");

builder.WebHost.ConfigureKestrel(options => options.Limits.MaxRequestBodySize = 1_410_000);
builder.Services.AddSingleton(_ => NpgsqlDataSource.Create(connectionString));
builder.Services.AddAuthentication(JwtBearerDefaults.AuthenticationScheme).AddJwtBearer(options =>
{
    options.Authority = authority;
    options.Audience = audience;
    options.MapInboundClaims = false;
    options.TokenValidationParameters.ValidIssuer = authority;
    if (privateOwner is Guid allowedOwner)
    {
        options.Events = new JwtBearerEvents
        {
            OnTokenValidated = context =>
            {
                var subjects = context.Principal!.FindAll("sub").Take(2).ToArray();
                var guestRead = context.HttpContext.GetEndpoint()?.Metadata.GetMetadata<Eyrax.Sync.ShareRead>() is not null;
                if (subjects.Length != 1 || !Guid.TryParseExact(subjects[0].Value, "D", out var owner)
                    || owner == Guid.Empty || (owner != allowedOwner && !guestRead))
                    context.Fail("Token subject is outside the private deployment.");
                return Task.CompletedTask;
            }
        };
    }
});
builder.Services.AddAuthorization(options => options.AddPolicy("ManageDevices", policy =>
    policy.RequireAuthenticatedUser().RequireClaim("eyrax_permission", "manage_devices")));
builder.Services.AddRateLimiter(options =>
{
    options.RejectionStatusCode = 429;
    // Authorization runs first, so "sub" is verified; one subject must not exhaust another's limit.
    options.AddPolicy("sync", context => RateLimitPartition.GetFixedWindowLimiter(
        context.User.FindFirstValue("sub") ?? "", _ => new FixedWindowRateLimiterOptions
        {
            PermitLimit = 120,
            Window = TimeSpan.FromMinutes(1),
            QueueLimit = 0
        }));
});
builder.Services.AddProblemDetails();
var app = builder.Build();
app.UseExceptionHandler();
app.UseAuthentication();
app.UseAuthorization();
app.UseRateLimiter();
var routes = app.MapGroup("/v1/vaults/{vaultId:guid}/operations")
    .RequireAuthorization().RequireRateLimiting("sync");

routes.MapPost("", async (Guid vaultId, Push request, ClaimsPrincipal user, NpgsqlDataSource db, CancellationToken ct) =>
{
    if (!TryIdentity(user, out var owner, out var device)) return Results.Unauthorized();
    if (request.OperationId == Guid.Empty || request.BaseRevision is null or < 0 or > MaxRevision
        || string.IsNullOrEmpty(request.Envelope)) return Results.BadRequest();
    if (request.Envelope.Length > ((MaxEnvelope + 2) / 3) * 4) return Results.StatusCode(413);
    byte[] envelope;
    try { envelope = Convert.FromBase64String(request.Envelope); }
    catch (FormatException) { return Results.BadRequest(); }
    if (envelope.Length > MaxEnvelope) return Results.StatusCode(413);
    if (envelope.Length == 0 || Convert.ToBase64String(envelope) != request.Envelope) return Results.BadRequest();

    await using var command = db.CreateCommand("SELECT outcome, revision FROM eyrax_sync.push($1,$2,$3,$4,$5,$6)");
    BindIdentity(command, owner, device, vaultId);
    command.Parameters.Add(new NpgsqlParameter<Guid> { TypedValue = request.OperationId });
    command.Parameters.Add(new NpgsqlParameter<long> { TypedValue = request.BaseRevision.Value });
    command.Parameters.Add(new NpgsqlParameter<byte[]> { TypedValue = envelope });
    await using var reader = await command.ExecuteReaderAsync(ct);
    if (!await reader.ReadAsync(ct)) throw new InvalidOperationException("Missing push outcome.");
    var outcome = reader.GetString(0);
    long? revision = reader.IsDBNull(1) ? null : reader.GetInt64(1);
    return outcome switch
    {
        "applied" => Results.Json(new { request.OperationId, revision }, statusCode: 201),
        "replayed" => Results.Ok(new { request.OperationId, revision }),
        "operation_id_reused" or "stale_revision" or "revision_limit" =>
            Results.Conflict(new { currentRevision = revision, code = outcome }),
        _ => Failure(outcome)
    };
});

routes.MapGet("", async (Guid vaultId, string? cursor, int? limit, ClaimsPrincipal user, NpgsqlDataSource db, CancellationToken ct) =>
{
    if (!TryIdentity(user, out var owner, out var device)) return Results.Unauthorized();
    if (!TryCursor(cursor, vaultId, out var after) || limit is < 1 or > 100) return Results.BadRequest();
    await using var command = db.CreateCommand(
        "SELECT outcome, device_id, operation_id, revision, base_revision, envelope, next_revision FROM eyrax_sync.pull($1,$2,$3,$4,$5)");
    BindIdentity(command, owner, device, vaultId);
    command.Parameters.Add(new NpgsqlParameter<long> { TypedValue = after });
    command.Parameters.Add(new NpgsqlParameter<int> { TypedValue = limit ?? 25 });
    await using var reader = await command.ExecuteReaderAsync(ct);
    var operations = new List<object>();
    string? nextCursor = null;
    while (await reader.ReadAsync(ct))
    {
        var outcome = reader.GetString(0);
        if (outcome == "empty") break;
        if (outcome != "ok") return Failure(outcome);
        operations.Add(new {
            deviceId = reader.GetGuid(1),
            revision = reader.GetInt64(3),
            push = new { operationId = reader.GetGuid(2), baseRevision = reader.GetInt64(4), envelope = reader.GetFieldValue<byte[]>(5) }
        });
        if (!reader.IsDBNull(6))
            nextCursor = FormattableString.Invariant($"{vaultId:N}.{reader.GetInt64(6)}");
    }
    return Results.Ok(new { operations, nextCursor });
});
var deviceConnection = builder.Configuration.GetConnectionString("DeviceAdmin");
var shareConnection = builder.Configuration.GetConnectionString("Shares");
using var shareDb = string.IsNullOrWhiteSpace(shareConnection) ? null : NpgsqlDataSource.Create(shareConnection);
if (shareDb is not null)
{
    var shares = app.MapGroup("/v1/shares/{id:guid}").RequireAuthorization().RequireRateLimiting("sync");
    shares.MapPut("", async (Guid id, Eyrax.Sync.ShareRequest request, ClaimsPrincipal user, CancellationToken ct) =>
    {
        if (!TryOwner(user, out var owner)) return Results.Unauthorized();
        if (id == Guid.Empty || request.VaultId == Guid.Empty || request.Recipient == Guid.Empty
            || request.Envelope is not { Length: > 0 and <= MaxEnvelope }) return Results.BadRequest();
        await using var command = shareDb.CreateCommand("SELECT eyrax_sync.create_share($1,$2,$3,$4,$5,$6)");
        command.Parameters.Add(new NpgsqlParameter<Guid> { TypedValue = owner });
        command.Parameters.Add(new NpgsqlParameter<Guid> { TypedValue = request.VaultId });
        command.Parameters.Add(new NpgsqlParameter<Guid> { TypedValue = id });
        command.Parameters.Add(new NpgsqlParameter<Guid> { TypedValue = request.Recipient });
        command.Parameters.Add(new NpgsqlParameter<byte[]> { TypedValue = request.Envelope });
        command.Parameters.Add(new NpgsqlParameter<DateTime> { TypedValue = request.ExpiresAt.UtcDateTime });
        return (bool)(await command.ExecuteScalarAsync(ct))! ? Results.StatusCode(201) : Results.Conflict();
    });
    shares.MapGet("", async (Guid id, ClaimsPrincipal user, HttpContext http, CancellationToken ct) =>
    {
        http.Response.Headers.CacheControl = "no-store";
        if (!TryOwner(user, out var recipient)) return Results.Unauthorized();
        await using var command = shareDb.CreateCommand("SELECT eyrax_sync.read_share($1,$2)");
        command.Parameters.Add(new NpgsqlParameter<Guid> { TypedValue = recipient });
        command.Parameters.Add(new NpgsqlParameter<Guid> { TypedValue = id });
        return await command.ExecuteScalarAsync(ct) is byte[] envelope
            ? Results.Bytes(envelope, "application/octet-stream") : Results.NotFound();
    }).WithMetadata(new Eyrax.Sync.ShareRead());
    shares.MapDelete("", async (Guid id, ClaimsPrincipal user, CancellationToken ct) =>
    {
        if (!TryOwner(user, out var owner)) return Results.Unauthorized();
        await using var command = shareDb.CreateCommand("SELECT eyrax_sync.revoke_share($1,$2)");
        command.Parameters.Add(new NpgsqlParameter<Guid> { TypedValue = owner });
        command.Parameters.Add(new NpgsqlParameter<Guid> { TypedValue = id });
        return (bool)(await command.ExecuteScalarAsync(ct))! ? Results.NoContent() : Results.NotFound();
    });
}
if (!string.IsNullOrWhiteSpace(deviceConnection))
{
    using var deviceDb = NpgsqlDataSource.Create(deviceConnection);
    var devices = app.MapGroup("/v1/devices/{deviceId:guid}")
        .RequireAuthorization("ManageDevices").RequireRateLimiting("sync");
    devices.MapPost("", (Guid deviceId, ClaimsPrincipal user, CancellationToken ct) =>
        ManageDevice(deviceDb, user, deviceId, true, ct));
    devices.MapDelete("", (Guid deviceId, ClaimsPrincipal user, CancellationToken ct) =>
        ManageDevice(deviceDb, user, deviceId, false, ct));
    app.Run();
}
else app.Run();

static async Task<IResult> ManageDevice(NpgsqlDataSource db, ClaimsPrincipal user, Guid device, bool register, CancellationToken ct)
{
    if (!Guid.TryParse(user.FindFirstValue("sub"), out var owner) || owner == Guid.Empty)
        return Results.Unauthorized();
    if (device == Guid.Empty) return Results.BadRequest();
    await using var command = db.CreateCommand(register
        ? "SELECT eyrax_sync.register_device($1,$2)"
        : "SELECT eyrax_sync.revoke_device($1,$2)");
    command.Parameters.Add(new NpgsqlParameter<Guid> { TypedValue = owner });
    command.Parameters.Add(new NpgsqlParameter<Guid> { TypedValue = device });
    var changed = (bool)(await command.ExecuteScalarAsync(ct))!;
    if (register) return changed ? Results.StatusCode(201) : Results.Conflict();
    return changed ? Results.NoContent() : Results.NotFound();
}

static bool TryOwner(ClaimsPrincipal user, out Guid owner)
{
    owner = default;
    var subjects = user.FindAll("sub").Take(2).ToArray();
    return subjects.Length == 1 && Guid.TryParseExact(subjects[0].Value, "D", out owner) && owner != Guid.Empty;
}

static bool TryIdentity(ClaimsPrincipal user, out Guid owner, out Guid device)
{
    device = default;
    return Guid.TryParse(user.FindFirstValue("sub"), out owner) && owner != Guid.Empty
        && Guid.TryParse(user.FindFirstValue("device_id"), out device) && device != Guid.Empty;
}

static bool TryCursor(string? cursor, Guid vault, out long after)
{
    after = 0;
    if (cursor is null) return true;
    if (cursor.Length is < 34 or > 49 || cursor[32] != '.') return false;
    return Guid.TryParseExact(cursor.AsSpan(0, 32), "N", out var cursorVault) && cursorVault == vault
        && long.TryParse(cursor.AsSpan(33), NumberStyles.None, CultureInfo.InvariantCulture, out after);
}

static void BindIdentity(NpgsqlCommand command, Guid owner, Guid device, Guid vault)
{
    foreach (var value in new[] { owner, device, vault })
        command.Parameters.Add(new NpgsqlParameter<Guid> { TypedValue = value });
}

static IResult Failure(string outcome) => outcome switch
{
    "invalid" => Results.BadRequest(),
    "unauthorized" => Results.Unauthorized(),
    "not_found" => Results.NotFound(),
    "too_large" => Results.StatusCode(413),
    _ => throw new InvalidOperationException("Unexpected replica outcome.")
};

record Push(Guid OperationId, long? BaseRevision, string? Envelope);

namespace Eyrax.Sync
{
    public sealed class ApiAssembly;
    internal sealed class ShareRead;
    internal sealed record ShareRequest(Guid VaultId, Guid Recipient, byte[]? Envelope, DateTimeOffset ExpiresAt);
}
