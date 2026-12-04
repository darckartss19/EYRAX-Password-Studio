using System;
using System.Diagnostics;
using System.Drawing;
using System.IO;
using System.Text;
using System.Threading.Tasks;
using System.Windows.Forms;

partial class EyraxWindow {
    bool synchronizing;

    async void SyncVault() {
        try { await ShowSyncDialog(); }
        catch (Exception error) {
            MessageBox.Show(this, error.Message, "EYRAX", MessageBoxButtons.OK, MessageBoxIcon.Warning);
        }
    }

    async Task ShowSyncDialog() {
        using (var dialog = new Form { Text = "Sincronización y dispositivos de prueba", StartPosition = FormStartPosition.CenterParent, ClientSize = new Size(550, 460), Font = Font, FormBorderStyle = FormBorderStyle.FixedDialog, MinimizeBox = false, MaximizeBox = false }) {
            var action = new ComboBox { Left = 20, Top = 38, Width = 510, DropDownStyle = ComboBoxStyle.DropDownList, AccessibleName = "Acción de sincronización" };
            action.Items.AddRange(new object[] { "Descargar", "Enviar", "Guardar copia remota del conflicto", "Autorizar dispositivo", "Revocar dispositivo", "Exportar clave cifrada", "Descargar con clave transferida", "Enviar con clave transferida", "Guardar copia remota con clave transferida" });
            action.SelectedIndex = 0;
            dialog.Controls.Add(new Label { Text = "Acción", Left = 20, Top = 12, Width = 510 });
            dialog.Controls.Add(action);
            var origin = SyncField(dialog, "Servidor HTTPS", 80, false);
            var vaultId = SyncField(dialog, "Identificador de bóveda", 136, false);
            var deviceId = SyncField(dialog, "Identificador de dispositivo", 192, false);
            var token = SyncField(dialog, "Token de acceso de prueba", 248, true);
            var tokenLabel = dialog.Controls[dialog.Controls.Count - 2];
            var key = SyncField(dialog, "Clave de sincronización ficticia (64 caracteres hexadecimales)", 304, true);
            var keyLabel = dialog.Controls[dialog.Controls.Count - 2];
            Action update = () => {
                var manage = action.SelectedIndex == 3 || action.SelectedIndex == 4;
                var exporting = action.SelectedIndex == 5;
                origin.Enabled = token.Enabled = !exporting;
                vaultId.Enabled = action.SelectedIndex < 2 || action.SelectedIndex >= 5;
                deviceId.Enabled = action.SelectedIndex == 1 || action.SelectedIndex >= 3;
                key.Enabled = !manage;
                keyLabel.Text = action.SelectedIndex >= 6 ? "Código de transferencia (64 caracteres hexadecimales)" : "Clave de sincronización ficticia (64 caracteres hexadecimales)";
                key.AccessibleName = keyLabel.Text;
                key.Clear();
                tokenLabel.Text = manage ? "Token de administración de prueba" : "Token de acceso de prueba";
                token.AccessibleName = tokenLabel.Text;
                token.Clear();
            };
            action.SelectedIndexChanged += (sender, args) => update();
            update();
            var ok = new Button { Text = "Continuar", Left = 300, Top = 397, Width = 110, DialogResult = DialogResult.OK };
            var cancel = new Button { Text = "Cancelar", Left = 420, Top = 397, Width = 110, DialogResult = DialogResult.Cancel };
            dialog.Controls.AddRange(new Control[] { ok, cancel });
            dialog.AcceptButton = ok;
            dialog.CancelButton = cancel;
            if (dialog.ShowDialog(this) != DialogResult.OK) return;
            var selected = action.SelectedIndex;
            if (selected < 3 || selected >= 6) {
                Require();
                if (source == null || dirty) throw new InvalidOperationException("Guarda la bóveda antes de sincronizar.");
            }
            if (selected == 4 && MessageBox.Show(this,
                "El dispositivo " + deviceId.Text.Trim() + " perderá acceso al servidor. Conserva las copias que ya descargó.",
                "Revocar dispositivo", MessageBoxButtons.YesNo, MessageBoxIcon.Warning, MessageBoxDefaultButton.Button2) != DialogResult.Yes) return;
            string package = null;
            if (selected >= 5) {
                using (FileDialog file = selected == 5 ? (FileDialog)new SaveFileDialog { DefaultExt = "eyrax-key", OverwritePrompt = false } : new OpenFileDialog()) {
                    file.Filter = "Clave cifrada de EYRAX (*.eyrax-key)|*.eyrax-key";
                    if (file.ShowDialog(this) != DialogResult.OK) return;
                    package = file.FileName;
                }
            }
            var previousStatus = status.Text;
            synchronizing = true;
            foreach (Control control in Controls[0].Controls)
                if (control != status) control.Enabled = false;
            status.Text = selected == 5 ? "Cifrando clave…" : selected == 3 || selected == 4 ? "Actualizando dispositivo…" : "Sincronizando…";
            try {
                if (selected == 5) {
                    var code = await ExportSyncKey(package, vaultId.Text.Trim(), deviceId.Text.Trim(), key.Text);
                    using (var result = new Form { Text = "Código de transferencia", ClientSize = new Size(620, 140), Font = Font, StartPosition = FormStartPosition.CenterParent, FormBorderStyle = FormBorderStyle.FixedDialog, MinimizeBox = false, MaximizeBox = false }) {
                        var codeBox = SyncField(result, "Envía este código por un canal distinto al del archivo.", 16, false);
                        codeBox.Width = 580;
                        codeBox.ReadOnly = true;
                        codeBox.Text = code;
                        var close = new Button { Text = "Cerrar", Left = 490, Top = 90, Width = 110, DialogResult = DialogResult.OK };
                        result.Controls.Add(close);
                        result.CancelButton = close;
                        result.ShowDialog(this);
                    }
                    status.Text = "Archivo de clave cifrada guardado.";
                } else if (selected == 6) {
                    await DownloadTransfer(origin.Text.Trim(), vaultId.Text.Trim(), deviceId.Text.Trim(), token.Text, key.Text, package);
                } else if (selected == 7) {
                    await SendTransfer(origin.Text.Trim(), vaultId.Text.Trim(), deviceId.Text.Trim(), token.Text, key.Text, package);
                } else if (selected == 8) {
                    var output = Path.Combine(work, "conflicto-" + Guid.NewGuid().ToString("N") + ".eyrax");
                    await RunSyncOperation(2, origin.Text.Trim(), vaultId.Text.Trim(), deviceId.Text.Trim(), token.Text, key.Text, output, package);
                } else if (selected >= 3)
                    await ManageDevice(selected == 4, origin.Text.Trim(), deviceId.Text.Trim(), token.Text);
                else
                    await RunSync(selected, origin.Text.Trim(), vaultId.Text.Trim(), deviceId.Text.Trim(), token.Text, key.Text);
            } catch {
                status.Text = previousStatus;
                throw;
            } finally {
                synchronizing = false;
                foreach (Control control in Controls[0].Controls)
                    if (control != status) control.Enabled = true;
            }
        }
    }

    async Task<string> ExportSyncKey(string package, string vaultId, string deviceId, string key) {
        var ids = TransferIds(vaultId, deviceId);
        if (!ValidSyncKey(key)) throw new InvalidOperationException("Introduce la clave de sincronización hexadecimal.");
        if (File.Exists(package)) throw new IOException("Elige un archivo nuevo para exportar la clave.");
        var arguments = "exportar-clave " + Quote(package) + " " + ids;
        var code = await Task.Run(() => ExecuteSync(arguments, key + "\n", false));
        if (!ValidSyncKey(code)) throw new IOException("El auxiliar no devolvió un código de transferencia válido.");
        return code;
    }

    async Task DownloadTransfer(string origin, string vaultId, string deviceId, string token, string code, string package) {
        var server = SyncServer(origin);
        var ids = TransferIds(vaultId, deviceId);
        if (!ValidSyncToken(token) || !ValidSyncKey(code))
            throw new InvalidOperationException("Comprueba el token y el código de transferencia.");
        var output = Path.Combine(work, "sincronizada-" + Guid.NewGuid().ToString("N") + ".eyrax");
        var arguments = "descargar-transferencia " + Quote(server.GetLeftPart(UriPartial.Authority)) + " "
            + Quote(source) + " " + Quote(output) + " " + ids + " " + Quote(package);
        var message = await ExecuteVaultSync(arguments, token, code);
        if (File.Exists(output)) OpenPrivate(output, masterPhrase == null ? null : (byte[])masterPhrase.Clone());
        status.Text = message;
    }

    static string TransferIds(string vaultId, string deviceId) {
        Guid vault, device;
        if (!Guid.TryParseExact(vaultId, "D", out vault) || vault == Guid.Empty
            || !Guid.TryParseExact(deviceId, "D", out device) || device == Guid.Empty)
            throw new InvalidOperationException("Comprueba los identificadores de bóveda y dispositivo.");
        return vault.ToString("D") + " " + device.ToString("D");
    }

    static bool ValidSyncKey(string key) {
        return System.Text.RegularExpressions.Regex.IsMatch(key, @"\A[0-9a-f]{64}\z");
    }

    TextBox SyncField(Form dialog, string label, int top, bool secret) {
        dialog.Controls.Add(new Label { Text = label, Left = 20, Top = top, Width = 510 });
        var box = new TextBox { Left = 20, Top = top + 24, Width = 510, AccessibleName = label, UseSystemPasswordChar = secret };
        dialog.Controls.Add(box);
        return box;
    }

    async Task RunSync(int action, string origin, string vaultId, string deviceId, string token, string key) {
        var output = Path.Combine(work, (action == 2 ? "conflicto-" : "sincronizada-") + Guid.NewGuid().ToString("N") + ".eyrax");
        await RunSyncTo(action, origin, vaultId, deviceId, token, key, output);
    }

    Task RunSyncTo(int action, string origin, string vaultId, string deviceId, string token, string key, string output) {
        return RunSyncOperation(action, origin, vaultId, deviceId, token, key, output, null);
    }

    Task SendTransfer(string origin, string vaultId, string deviceId, string token, string code, string package) {
        var output = Path.Combine(work, "sincronizada-" + Guid.NewGuid().ToString("N") + ".eyrax");
        return RunSyncOperation(1, origin, vaultId, deviceId, token, code, output, package);
    }

    async Task RunSyncOperation(int action, string origin, string vaultId, string deviceId, string token, string key, string output, string package) {
        var server = SyncServer(origin);
        Guid vault, device;
        if ((action != 2 && !Guid.TryParseExact(vaultId, "D", out vault))
            || (action == 1 && !Guid.TryParseExact(deviceId, "D", out device)))
            throw new InvalidOperationException("Comprueba los identificadores de bóveda y dispositivo.");
        if (!ValidSyncKey(key)
            || !ValidSyncToken(token))
            throw new InvalidOperationException("Comprueba el token y la clave hexadecimal.");
        var command = new[] { "descargar", "enviar", "copia-remota" }[action];
        if (package != null) command += "-transferencia";
        var arguments = command + " " + Quote(server.GetLeftPart(UriPartial.Authority)) + " " + Quote(source) + " " + Quote(output);
        if (action != 2) arguments += " " + Guid.Parse(vaultId).ToString("D");
        if (action == 2 && package != null) arguments += " " + TransferIds(vaultId, deviceId);
        if (action == 1) {
            // The same saved snapshot and destination reuse the same operation after restart.
            Guid job;
            using (var hash = System.Security.Cryptography.SHA256.Create())
            using (var file = File.OpenRead(source)) {
                if (file.Length > 1048576) throw new IOException("La bóveda supera el límite de la demo.");
                var binding = Encoding.UTF8.GetBytes(server.GetLeftPart(UriPartial.Authority) + "|" + Guid.Parse(vaultId).ToString("D") + "|" + Guid.Parse(deviceId).ToString("D") + "|" + Convert.ToBase64String(hash.ComputeHash(file)));
                var digest = hash.ComputeHash(binding);
                var id = new byte[16];
                Array.Copy(digest, id, id.Length);
                job = new Guid(id);
            }
            arguments += " " + Guid.Parse(deviceId).ToString("D") + " " + job.ToString("D")
                + " " + Quote(Path.Combine(work, "pendiente-" + job.ToString("D") + ".json"));
        }
        if (package != null) arguments += " " + Quote(package);
        var message = await ExecuteVaultSync(arguments, token, key);
        if (File.Exists(output) && action != 2) OpenPrivate(output, masterPhrase == null ? null : (byte[])masterPhrase.Clone());
        status.Text = File.Exists(output) && action == 2 ? "Copia remota guardada en " + Path.GetFileName(output) : message;
    }

    async Task ManageDevice(bool revoke, string origin, string deviceId, string token) {
        var server = SyncServer(origin);
        Guid device;
        if (!Guid.TryParseExact(deviceId, "D", out device) || device == Guid.Empty)
            throw new InvalidOperationException("Comprueba el identificador del dispositivo.");
        if (!ValidSyncToken(token)) throw new InvalidOperationException("Introduce un token de administración válido.");
        var arguments = (revoke ? "revocar " : "autorizar ") + Quote(server.GetLeftPart(UriPartial.Authority)) + " " + device.ToString("D");
        status.Text = await Task.Run(() => ExecuteSync(arguments, token + "\n", true));
    }

    static Uri SyncServer(string origin) {
        Uri server;
        if (!Uri.TryCreate(origin, UriKind.Absolute, out server) || server.Scheme != Uri.UriSchemeHttps
            || server.AbsolutePath != "/" || server.UserInfo.Length != 0 || server.Query.Length != 0 || server.Fragment.Length != 0)
            throw new InvalidOperationException("Introduce solo el origen HTTPS del servidor.");
        return server;
    }

    static bool ValidSyncToken(string token) {
        return !string.IsNullOrWhiteSpace(token) && token.Length <= 16384 && token.IndexOfAny(new[] { '\r', '\n' }) < 0;
    }

    Task<string> ExecuteVaultSync(string arguments, string token, string key) {
        var phrase = masterPhrase ?? Encoding.UTF8.GetBytes("eyrax-public-demo-only-2026");
        return Task.Run(() => ExecuteSync(arguments, token + "\n" + key + "\n", false, phrase));
    }

    static string ExecuteSync(string arguments, string standardInput, bool managingDevice, byte[] phrase = null, string helper = "eyrax-sync.exe") {
        var executable = Path.Combine(Path.GetDirectoryName(typeof(EyraxWindow).Assembly.Location), helper);
        var info = new ProcessStartInfo(executable, arguments) {
            UseShellExecute = false, CreateNoWindow = true, RedirectStandardInput = true,
            RedirectStandardOutput = true, RedirectStandardError = true, StandardOutputEncoding = Encoding.UTF8
        };
        using (var child = Process.Start(info)) {
            var input = Encoding.UTF8.GetBytes(standardInput);
            try {
                if (phrase != null) {
                    child.StandardInput.BaseStream.Write(phrase, 0, phrase.Length);
                    child.StandardInput.BaseStream.WriteByte(10);
                }
                child.StandardInput.BaseStream.Write(input, 0, input.Length);
                child.StandardInput.Close();
            } finally { Array.Clear(input, 0, input.Length); }
            child.ErrorDataReceived += (sender, args) => {};
            child.BeginErrorReadLine();
            var result = child.StandardOutput.ReadToEndAsync();
            if (!child.WaitForExit(45000)) {
                child.Kill();
                child.WaitForExit();
                if (helper == "eyrax-share.exe") throw new IOException("Se agotó el tiempo de la operación de compartición.");
                throw new IOException(managingDevice ? "Se agotó el tiempo de respuesta del servidor." : "Se agotó el tiempo de sincronización. Puedes reintentar el mismo envío.");
            }
            if (child.ExitCode != 0) {
                if (helper == "eyrax-import.exe") throw new IOException("No se pudo importar el JSON. Comprueba que sea una exportación personal sin cifrar y que contenga credenciales compatibles.");
                if (helper == "eyrax-share.exe") throw new IOException("No se pudo procesar la copia compartida. Comprueba el archivo, el código y que el destino sea nuevo.");
                if (managingDevice && child.ExitCode == 10)
                    throw new IOException("El servidor rechazó el cambio de estado del dispositivo.");
                if (managingDevice && child.ExitCode == 11)
                    throw new IOException("Acceso rechazado. Comprueba el permiso de administración del token.");
                throw new IOException(SyncFailureMessage(child.ExitCode));
            }
            return result.GetAwaiter().GetResult().Trim();
        }
    }

    static string SyncFailureMessage(int code) {
        switch (code) {
            case 10: return "Conflicto de revisión. Usa la opción de guardar copia remota que corresponda al tipo de clave utilizado.";
            case 11: return "Acceso rechazado. Comprueba que el token siga vigente y que el dispositivo esté autorizado.";
            case 12: return "No se pudo conectar al servidor HTTPS. Comprueba la conexión y vuelve a intentarlo.";
            case 13: return "Hay cambios locales pendientes o el punto de sincronización no coincide. Revisa la copia remota antes de continuar.";
            case 14: return "El recurso no está disponible para esta cuenta.";
            default: return "No se completó la sincronización. Comprueba el servidor, el acceso y la clave.";
        }
    }
}
