using System.IdentityModel.Tokens.Jwt;
using System.Diagnostics;
using System.Security.Cryptography.X509Certificates;
using System.Net;
using System.Net.Http.Headers;
using System.Net.Http.Json;
using System.Security.Claims;
using System.Security.Cryptography;
using System.Text.Json;
using Microsoft.AspNetCore.Authentication.JwtBearer;
using Microsoft.AspNetCore.Mvc.Testing;
using Microsoft.AspNetCore.Hosting;
using Microsoft.AspNetCore.Server.Kestrel.Https;
using Microsoft.AspNetCore.Hosting.Server;
using Microsoft.AspNetCore.Hosting.Server.Features;
using Microsoft.Extensions.DependencyInjection;
using Microsoft.IdentityModel.Protocols;
using Microsoft.IdentityModel.Protocols.OpenIdConnect;
using Microsoft.IdentityModel.Tokens;

const string issuer = "https://issuer.example.invalid";
const string audience = "eyrax-integration";
var privateMode = Environment.GetEnvironmentVariable("Sync__PrivateOwnerId") is not null;
if (string.IsNullOrWhiteSpace(Environment.GetEnvironmentVariable("ConnectionStrings__Sync")))
    throw new InvalidOperationException("Set ConnectionStrings__Sync for the isolated test database.");
Environment.SetEnvironmentVariable("Sync__Authority", issuer);
Environment.SetEnvironmentVariable("Sync__Audience", audience);
using var rsa = RSA.Create(2048);
var key = new RsaSecurityKey(rsa) { KeyId = "test-key" };
var metadata = new OpenIdConnectConfiguration { Issuer = issuer };
metadata.SigningKeys.Add(key);
using var factory = new WebApplicationFactory<Eyrax.Sync.ApiAssembly>().WithWebHostBuilder(host =>
{
    host.UseContentRoot(AppContext.BaseDirectory);
    host.ConfigureServices(services => services.PostConfigure<JwtBearerOptions>(
        JwtBearerDefaults.AuthenticationScheme,
        options => options.ConfigurationManager = new StaticConfigurationManager<OpenIdConnectConfiguration>(metadata)));
});
var rustTest = Environment.GetEnvironmentVariable("EYRAX_RUST_TLS_TEST");
using var tlsKey = RSA.Create(2048);
var certificateRequest = new CertificateRequest("CN=localhost", tlsKey, HashAlgorithmName.SHA256, RSASignaturePadding.Pkcs1);
var names = new SubjectAlternativeNameBuilder();
names.AddDnsName("localhost");
names.AddIpAddress(IPAddress.Loopback);
certificateRequest.CertificateExtensions.Add(names.Build());
using var generatedCertificate = certificateRequest.CreateSelfSigned(DateTimeOffset.UtcNow.AddMinutes(-5), DateTimeOffset.UtcNow.AddHours(1));
var pfx = generatedCertificate.Export(X509ContentType.Pfx);
using var certificate = X509CertificateLoader.LoadPkcs12(pfx, null);
CryptographicOperations.ZeroMemory(pfx);
if (!string.IsNullOrEmpty(rustTest))
    factory.UseKestrel(options => options.Listen(IPAddress.Loopback, 0, endpoint =>
    {
        endpoint.Protocols = Microsoft.AspNetCore.Server.Kestrel.Core.HttpProtocols.Http1;
        endpoint.UseHttps(https =>
        {
            https.ServerCertificate = certificate;
            https.SslProtocols = System.Security.Authentication.SslProtocols.Tls12;
        });
    }));
using var client = factory.CreateClient();
string route = $"/v1/vaults/{Id(1)}/operations";

string Token(int owner, int device, string tokenAudience = audience) =>
    new JwtSecurityTokenHandler().WriteToken(new JwtSecurityToken(
        issuer, tokenAudience, [new Claim("sub", Id(owner)), new Claim("device_id", Id(device))],
        DateTime.UtcNow.AddMinutes(-1), DateTime.UtcNow.AddMinutes(5),
        new SigningCredentials(key, SecurityAlgorithms.RsaSha256)));

async Task<JsonElement> Request(HttpMethod method, string url, HttpStatusCode expected, string? token = null, object? body = null)
{
    using var request = new HttpRequestMessage(method, url);
    if (token is not null) request.Headers.Authorization = new AuthenticationHeaderValue("Bearer", token);
    if (body is not null) request.Content = JsonContent.Create(body);
    using var response = await client.SendAsync(request);
    if (response.StatusCode != expected)
        throw new InvalidOperationException($"{method}: expected {(int)expected}, got {(int)response.StatusCode}");
    return response.Content.Headers.ContentType?.MediaType == "application/json"
        ? await response.Content.ReadFromJsonAsync<JsonElement>() : default;
}

var first = Token(2, 3);
var second = Token(2, 4);
string Manager(int owner) => new JwtSecurityTokenHandler().WriteToken(new JwtSecurityToken(
    issuer, audience, [new Claim("sub", Id(owner)), new Claim("eyrax_permission", "manage_devices")],
    DateTime.UtcNow.AddMinutes(-1), DateTime.UtcNow.AddMinutes(5),
    new SigningCredentials(key, SecurityAlgorithms.RsaSha256)));
if (!string.IsNullOrEmpty(rustTest))
{
    var address = factory.Services.GetRequiredService<IServer>().Features
        .Get<IServerAddressesFeature>()!.Addresses.Single();
    var child = new ProcessStartInfo(rustTest) { UseShellExecute = false };
    if (Path.GetExtension(rustTest).Equals(".ps1", StringComparison.OrdinalIgnoreCase))
    {
        child.FileName = "powershell.exe";
        child.ArgumentList.Add("-NoProfile");
        child.ArgumentList.Add("-STA");
        child.ArgumentList.Add("-EncodedCommand");
        child.Environment["EYRAX_DESKTOP_TEST_SCRIPT"] = Path.GetFullPath(rustTest);
        const string runDesktopTest = "& ([scriptblock]::Create([IO.File]::ReadAllText($env:EYRAX_DESKTOP_TEST_SCRIPT)))";
        child.ArgumentList.Add(Convert.ToBase64String(System.Text.Encoding.Unicode.GetBytes(runDesktopTest)));
    }
    else
    {
        var filter = Environment.GetEnvironmentVariable("EYRAX_RUST_TLS_FILTER") ?? "sync_http::tests::sync_against_api";
        if (filter is not ("sync_http::tests::sync_against_api" or "sync::tests::shares_against_api"))
            throw new InvalidOperationException("Unknown Rust integration test filter.");
        child.ArgumentList.Add(filter);
        child.ArgumentList.Add("--exact");
        child.ArgumentList.Add("--ignored");
        child.ArgumentList.Add("--nocapture");
        child.RedirectStandardOutput = true;
    }
    child.Environment["EYRAX_SYNC_ORIGIN"] = address;
    child.Environment["EYRAX_SYNC_TEST_CERT"] = Convert.ToBase64String(certificate.RawData);
    child.Environment["EYRAX_SYNC_SENDER"] = first;
    child.Environment["EYRAX_SYNC_RECEIVER"] = second;
    child.Environment["EYRAX_SYNC_MANAGER"] = Manager(2);
    child.Environment["EYRAX_SHARE_GUEST"] = Token(6, 5);
    using var process = Process.Start(child) ?? throw new InvalidOperationException("Rust test did not start.");
    var output = child.RedirectStandardOutput ? process.StandardOutput.ReadToEndAsync() : null;
    await process.WaitForExitAsync();
    if (process.ExitCode != 0) throw new InvalidOperationException("Rust HTTPS test failed.");
    if (output is not null)
    {
        var text = await output;
        if (!text.Contains("1 passed; 0 failed; 0 ignored;", StringComparison.Ordinal))
            throw new InvalidOperationException("Expected exactly one successful Rust integration test.");
        Console.WriteLine("PASS: one Rust integration test against actual HTTPS API and isolated PostgreSQL.");
    }
    return;
}
var operation = new { operationId = Id(7), baseRevision = 0, envelope = "q80=" };
var newDeviceRoute = $"/v1/devices/{Id(10)}";
await Request(HttpMethod.Post, newDeviceRoute, HttpStatusCode.Forbidden, first);
await Request(HttpMethod.Post, newDeviceRoute, HttpStatusCode.Created, Manager(2));
await Request(HttpMethod.Delete, newDeviceRoute, privateMode ? HttpStatusCode.Unauthorized : HttpStatusCode.NotFound, Manager(6));
await Request(HttpMethod.Get, route, HttpStatusCode.OK, Token(2, 10));
await Request(HttpMethod.Delete, newDeviceRoute, HttpStatusCode.NoContent, Manager(2));
await Request(HttpMethod.Get, route, HttpStatusCode.Unauthorized, Token(2, 10));
await Request(HttpMethod.Post, newDeviceRoute, HttpStatusCode.Conflict, Manager(2));
Console.WriteLine("PASS: device administration policy and revocation.");

if (!string.IsNullOrWhiteSpace(Environment.GetEnvironmentVariable("ConnectionStrings__Shares")))
{
    var share = $"/v1/shares/{Id(20)}";
    var guest = Token(6, 5);
    var envelope = new byte[] { 1, 2, 3 };
    var grant = new { VaultId = Id(1), Recipient = Id(6), Envelope = envelope, ExpiresAt = DateTimeOffset.UtcNow.AddHours(1) };
    await Request(HttpMethod.Put, share, privateMode ? HttpStatusCode.Unauthorized : HttpStatusCode.Conflict, guest, grant);
    await Request(HttpMethod.Put, share, HttpStatusCode.Created, first, grant);
    await Request(HttpMethod.Get, share, HttpStatusCode.Unauthorized);
    await Request(HttpMethod.Get, share, HttpStatusCode.NotFound, first);
    using var get = new HttpRequestMessage(HttpMethod.Get, share);
    get.Headers.Authorization = new AuthenticationHeaderValue("Bearer", guest);
    using var response = await client.SendAsync(get);
    if (response.StatusCode != HttpStatusCode.OK || response.Headers.CacheControl?.NoStore != true
        || !(await response.Content.ReadAsByteArrayAsync()).SequenceEqual(envelope))
        throw new InvalidOperationException("The designated guest must receive the encrypted envelope without caching.");
    await Request(HttpMethod.Delete, share, privateMode ? HttpStatusCode.Unauthorized : HttpStatusCode.NotFound, guest);
    await Request(HttpMethod.Delete, share, HttpStatusCode.NoContent, first);
    await Request(HttpMethod.Get, share, HttpStatusCode.NotFound, guest);
    await Request(HttpMethod.Put, share, HttpStatusCode.Conflict, first, grant);
    await Request(HttpMethod.Put, $"/v1/shares/{Id(21)}", HttpStatusCode.Conflict, first, grant with { ExpiresAt = DateTimeOffset.UtcNow.AddMinutes(-1) });
    await Request(HttpMethod.Put, $"/v1/shares/{Id(21)}", HttpStatusCode.Conflict, first, grant with { ExpiresAt = DateTimeOffset.UtcNow.AddDays(8) });
    var expiringShare = $"/v1/shares/{Id(22)}";
    var expiry = DateTimeOffset.UtcNow.AddSeconds(8);
    await Request(HttpMethod.Put, expiringShare, HttpStatusCode.Created, first, grant with { ExpiresAt = expiry });
    await Request(HttpMethod.Get, expiringShare, HttpStatusCode.OK, guest);
    await Request(HttpMethod.Get, expiringShare, HttpStatusCode.NotFound, Token(7, 8));
    var remaining = expiry.AddSeconds(1) - DateTimeOffset.UtcNow;
    if (remaining > TimeSpan.Zero) await Task.Delay(remaining);
    await Request(HttpMethod.Get, expiringShare, HttpStatusCode.NotFound, guest);
    await Request(HttpMethod.Get, route, privateMode ? HttpStatusCode.Unauthorized : HttpStatusCode.NotFound, guest);
    Console.WriteLine("PASS: owner-only encrypted sharing, recipient download, expiration and revocation.");

    // T18: each grant is bound to one item and one recipient; a recipient never gains write access.
    var otherGuest = Token(7, 8);
    var forGuest = $"/v1/shares/{Id(23)}";
    var forOther = $"/v1/shares/{Id(24)}";
    var guestEnvelope = new byte[] { 4, 5, 6 };
    await Request(HttpMethod.Put, forGuest, HttpStatusCode.Created, first, grant with { Envelope = guestEnvelope });
    await Request(HttpMethod.Put, forOther, HttpStatusCode.Created, first, grant with { Recipient = Id(7), Envelope = new byte[] { 7 } });
    await Request(HttpMethod.Get, forOther, HttpStatusCode.NotFound, guest);
    await Request(HttpMethod.Get, forGuest, HttpStatusCode.NotFound, otherGuest);
    await Request(HttpMethod.Get, forOther, HttpStatusCode.OK, otherGuest);
    var guestDenied = privateMode ? HttpStatusCode.Unauthorized : HttpStatusCode.Conflict;
    await Request(HttpMethod.Put, forGuest, guestDenied, guest, grant with { Envelope = new byte[] { 9 } });
    await Request(HttpMethod.Put, $"/v1/shares/{Id(25)}", guestDenied, guest, grant with { Recipient = Id(7) });
    await Request(HttpMethod.Get, $"/v1/shares/{Id(25)}", HttpStatusCode.NotFound, otherGuest);
    await Request(HttpMethod.Delete, forOther, privateMode ? HttpStatusCode.Unauthorized : HttpStatusCode.NotFound, guest);
    await Request(HttpMethod.Get, forOther, HttpStatusCode.OK, otherGuest);
    await Request(HttpMethod.Post, route, privateMode ? HttpStatusCode.Unauthorized : HttpStatusCode.NotFound, guest,
        new { operationId = Id(26), baseRevision = 0, envelope = "AA==" });
    using (var check = new HttpRequestMessage(HttpMethod.Get, forGuest))
    {
        check.Headers.Authorization = new AuthenticationHeaderValue("Bearer", guest);
        using var kept = await client.SendAsync(check);
        if (kept.StatusCode != HttpStatusCode.OK || !(await kept.Content.ReadAsByteArrayAsync()).SequenceEqual(guestEnvelope))
            throw new InvalidOperationException("A recipient's write attempt must not alter the granted envelope.");
    }
    await Request(HttpMethod.Delete, forGuest, HttpStatusCode.NoContent, first);
    await Request(HttpMethod.Get, forGuest, HttpStatusCode.NotFound, guest);
    await Request(HttpMethod.Get, forOther, HttpStatusCode.OK, otherGuest);
    await Request(HttpMethod.Delete, forOther, HttpStatusCode.NoContent, first);
    Console.WriteLine("PASS: per-item, per-recipient read grants; cross-recipient access and recipient writes rejected.");
}
await Request(HttpMethod.Get, route, HttpStatusCode.Unauthorized);
await Request(HttpMethod.Get, route, HttpStatusCode.Unauthorized, Token(2, 3, "wrong-audience"));
await Request(HttpMethod.Get, route, privateMode ? HttpStatusCode.Unauthorized : HttpStatusCode.NotFound, Token(6, 5));
await Request(HttpMethod.Get, route, HttpStatusCode.Unauthorized, Token(2, 9));
var receipt = await Request(HttpMethod.Post, route, HttpStatusCode.Created, first, operation);
Require(receipt.GetProperty("revision").GetInt64() == 1);
receipt = await Request(HttpMethod.Post, route, HttpStatusCode.OK, first, operation);
Require(receipt.GetProperty("revision").GetInt64() == 1);
var conflict = await Request(HttpMethod.Post, route, HttpStatusCode.Conflict, second, operation);
Require(conflict.GetProperty("code").GetString() == "stale_revision");
await Request(HttpMethod.Post, route, HttpStatusCode.Created, second,
    new { operationId = Id(8), baseRevision = 1, envelope = "Eg==" });
var page = await Request(HttpMethod.Get, route + "?limit=1", HttpStatusCode.OK, second);
Require(page.GetProperty("operations")[0].GetProperty("push").GetProperty("envelope").GetString() == "q80=");
var cursor = page.GetProperty("nextCursor").GetString();
page = await Request(HttpMethod.Get, route + "?cursor=" + cursor, HttpStatusCode.OK, first);
Require(page.GetProperty("operations")[0].GetProperty("revision").GetInt64() == 2);
Require(page.GetProperty("nextCursor").ValueKind == JsonValueKind.Null);
await Request(HttpMethod.Get, route + "?cursor=" + Id(99).Replace("-", "") + ".1", HttpStatusCode.BadRequest, first);
Console.WriteLine("PASS: authenticated API, limited PostgreSQL role, retry, conflict and pagination.");

if (!string.IsNullOrWhiteSpace(Environment.GetEnvironmentVariable("ConnectionStrings__Shares")))
{
    // A guest who exhausts the limit must not stop the owner from syncing or revoking.
    async Task<HttpResponseMessage> GuestRead()
    {
        using var read = new HttpRequestMessage(HttpMethod.Get, $"/v1/shares/{Id(20)}");
        read.Headers.Authorization = new AuthenticationHeaderValue("Bearer", Token(6, 5));
        return await client.SendAsync(read);
    }
    var limited = false;
    for (var i = 0; i < 250 && !limited; i++)
    {
        using var attempt = await GuestRead();
        limited = attempt.StatusCode == HttpStatusCode.TooManyRequests;
        Require(limited || attempt.StatusCode == HttpStatusCode.NotFound);
    }
    Require(limited);
    await Request(HttpMethod.Get, route, HttpStatusCode.OK, first);
    await Request(HttpMethod.Delete, $"/v1/shares/{Id(20)}", HttpStatusCode.NotFound, first);
    Console.WriteLine("PASS: request limit is isolated per authenticated subject.");
}

// Losing the database connection mid-write must leave nothing applied, and the identical retry must succeed once.
await using (var admin = new Npgsql.NpgsqlConnection(
    $"Host={Environment.GetEnvironmentVariable("PGHOST")};Port={Environment.GetEnvironmentVariable("PGPORT")};Database=postgres;Username=postgres;Password={Environment.GetEnvironmentVariable("PGPASSWORD")}"))
{
    await admin.OpenAsync();
    async Task<long> Admin(string sql)
    {
        await using var command = new Npgsql.NpgsqlCommand(sql, admin);
        return Convert.ToInt64(await command.ExecuteScalarAsync());
    }
    var interrupted = new { operationId = Id(30), baseRevision = 2, envelope = "MA==" };
    const string waiting = "FROM pg_stat_activity WHERE usename = 'eyrax_test' AND wait_event_type = 'Lock'";
    await using (var hold = await admin.BeginTransactionAsync())
    {
        await Admin($"SELECT revision FROM eyrax_sync.vaults WHERE id = '{Id(1)}' FOR UPDATE");
        var write = Request(HttpMethod.Post, route, HttpStatusCode.InternalServerError, first, interrupted);
        // pg_stat_activity is cached per transaction.
        for (var i = 0; i < 100 && await Admin($"SELECT count(*) {waiting}") != 1; i++)
        {
            await Task.Delay(100);
            await Admin("SELECT 1 FROM pg_stat_clear_snapshot()");
        }
        Require(await Admin($"SELECT count(*) FILTER (WHERE pg_terminate_backend(pid)) {waiting}") == 1);
        await write;
        await hold.RollbackAsync();
    }
    Require(await Admin($"SELECT revision FROM eyrax_sync.vaults WHERE id = '{Id(1)}'") == 2);
    Require(await Admin("SELECT count(*) FROM eyrax_sync.operations") == 2);
    Require((await Request(HttpMethod.Post, route, HttpStatusCode.Created, first, interrupted)).GetProperty("revision").GetInt64() == 3);
    Require((await Request(HttpMethod.Post, route, HttpStatusCode.OK, first, interrupted)).GetProperty("revision").GetInt64() == 3);
    Console.WriteLine("PASS: database connection lost mid-write applies nothing; identical retry applies once.");
}

// Port 1 has no server: an unreachable database must fail without exposing connection details.
Environment.SetEnvironmentVariable("ConnectionStrings__Sync",
    "Host=127.0.0.1;Port=1;Database=postgres;Username=eyrax_unreachable;Password=synthetic;Timeout=5");
using (var offline = factory.WithWebHostBuilder(_ => { }))
using (var offlineClient = offline.CreateClient())
using (var read = new HttpRequestMessage(HttpMethod.Get, route))
{
    read.Headers.Authorization = new AuthenticationHeaderValue("Bearer", first);
    using var response = await offlineClient.SendAsync(read);
    var body = await response.Content.ReadAsStringAsync();
    Require(response.StatusCode == HttpStatusCode.InternalServerError);
    Require(!body.Contains("eyrax_unreachable", StringComparison.Ordinal) && !body.Contains("127.0.0.1", StringComparison.Ordinal)
        && !body.Contains("Npgsql", StringComparison.Ordinal));
    Console.WriteLine("PASS: unreachable database returns an opaque 500.");
}

static string Id(int n) => $"00000000-0000-4000-8000-{n:D12}";
static void Require(bool condition)
{
    if (!condition) throw new InvalidOperationException("Unexpected response body.");
}
