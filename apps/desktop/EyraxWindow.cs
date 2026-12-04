using System;
using System.IO;
using System.Text;
using System.Threading.Tasks;
using System.Diagnostics;
using System.Drawing;
using System.Windows.Forms;
using System.Collections.Generic;
using System.Text.RegularExpressions;

partial class EyraxWindow : Form {
    readonly string engine = Path.Combine(Path.GetDirectoryName(typeof(EyraxWindow).Assembly.Location), "eyrax-local-windows-x64.exe");
    readonly string recoveryEngine = Path.Combine(Path.GetDirectoryName(typeof(EyraxWindow).Assembly.Location), "eyrax-recovery-windows-x64.exe");
    readonly string work = Path.GetFullPath(Path.Combine(Path.GetDirectoryName(typeof(EyraxWindow).Assembly.Location), "..", "work"));
    readonly ListBox list = new ListBox();
    readonly TextBox search = new TextBox();
    readonly List<string> entryRows = new List<string>();
    readonly Label status = new Label();
    Process session;
    byte[] masterPhrase;
    string source, target;
    string lockedPath;
    Button lockButton;
    bool dirty;
    [STAThread] static void Main() {
        Application.EnableVisualStyles();
        Application.SetCompatibleTextRenderingDefault(false);
        Application.Run(new EyraxWindow());
    }
    EyraxWindow() {
        Text = "EYRAX Password Studio";
        StartPosition = FormStartPosition.CenterScreen;
        ClientSize = new Size(920, 550);
        MinimumSize = new Size(850, 480);
        Font = new Font("Segoe UI", 11);
        BackColor = Color.FromArgb(239, 244, 248);
        var layout = new TableLayoutPanel { Dock = DockStyle.Fill, Padding = new Padding(22), ColumnCount = 1, RowCount = 6 };
        layout.RowStyles.Add(new RowStyle(SizeType.Absolute, 66));
        layout.RowStyles.Add(new RowStyle(SizeType.Absolute, 85));
        layout.RowStyles.Add(new RowStyle(SizeType.Absolute, 37));
        layout.RowStyles.Add(new RowStyle(SizeType.Percent, 100));
        layout.RowStyles.Add(new RowStyle(SizeType.Absolute, 125));
        layout.RowStyles.Add(new RowStyle(SizeType.Absolute, 42));
        Controls.Add(layout);
        var heading = new Label { Text = "Bóveda local   /   EYRAX Password Studio", Font = new Font("Segoe UI Semibold", 22), Dock = DockStyle.Fill, ForeColor = Color.FromArgb(22, 43, 57) };
        layout.Controls.Add(heading);
        var files = new FlowLayoutPanel { Dock = DockStyle.Fill };
        layout.Controls.Add(files);
        Button(files, "Nueva bóveda", NewVault);
        Button(files, "Abrir archivo", Browse);
        Button(files, "Importar JSON", ImportJson);
        Button(files, "Guardar", Save);
        Button(files, "Guardar como", SaveAs);
        Button(files, "Exportar copia", Backup);
        lockButton = Button(files, "Bloquear bóveda", ToggleVaultLock);
        Button(files, "Restaurar respaldo", RestoreBackup);
        Button(files, "Verificar respaldo", VerifyBackup);
        Button(files, "Sincronizar", SyncVault);
        var finder = new FlowLayoutPanel { Dock = DockStyle.Fill, WrapContents = false };
        finder.Controls.Add(new Label { Text = "Buscar por título o categoría", AutoSize = true, Margin = new Padding(0, 5, 12, 0) });
        search.Width = 320;
        search.AccessibleName = "Buscar por título o categoría";
        search.TextChanged += (sender, args) => FilterEntries();
        finder.Controls.Add(search);
        layout.Controls.Add(finder);
        list.Dock = DockStyle.Fill;
        list.HorizontalScrollbar = true;
        list.AccessibleName = "Entradas de la bóveda";
        layout.Controls.Add(list);
        var entries = new FlowLayoutPanel { Dock = DockStyle.Fill, AutoScroll = true };
        layout.Controls.Add(entries);
        Button(entries, "Añadir entrada ficticia", () => { Require(); Send("nueva"); Expect("Entrada ficticia "); Changed(); });
        Button(entries, "Nueva credencial", AddLogin);
        Button(entries, "Ver credencial", ViewLogin);
        Button(entries, "Editar datos", EditLogin);
        Button(entries, "Mover", MoveEntry);
        Button(entries, "Proponer contraseña", Propose);
        Button(entries, "Cambiar contraseña", ReplacePassword);
        Button(entries, "Historial", ShowPasswordHistory);
        Button(entries, "Quitar", Remove);
        Button(entries, "Papelera", ShowTrash);
        Button(entries, "Auditar", Audit);
        Button(entries, "Comprobar exposición", AuditExposure);
        Button(entries, "TOTP", Totp);
        Button(entries, "Configurar TOTP", () => ConfigureTotp(Selected()));
        Button(entries, "Compartir entrada", ShareSelected);
        Button(entries, "Abrir copia compartida", BrowseShared);
        Button(entries, "Abrir invitación", BrowseShareInvitation);
        Button(entries, "Publicar invitación", () => ManageShareInvitation(false));
        Button(entries, "Revocar invitación", () => ManageShareInvitation(true));
        status.Dock = DockStyle.Fill;
        status.Text = "Demostración con clave pública. Usa solo datos ficticios.";
        layout.Controls.Add(status);
        FormClosing += (sender, args) => { if (synchronizing || !CanClose()) args.Cancel = true; else CloseVault(); };
    }
    Button Button(FlowLayoutPanel panel, string label, Action action) {
        var button = new Button { Text = label, AutoSize = true, Height = 35, Margin = new Padding(0, 0, 8, 4) };
        button.Click += (sender, args) => {
            try { UseWaitCursor = true; action(); }
            catch (Exception error) { MessageBox.Show(this, error.Message, "EYRAX", MessageBoxButtons.OK, MessageBoxIcon.Warning); }
            finally { UseWaitCursor = false; }
        };
        panel.Controls.Add(button);
        return button;
    }
    void Require() { if (session == null || session.HasExited) throw new InvalidOperationException("Abre o crea una bóveda primero."); }
    bool CanClose() { return !dirty || MessageBox.Show(this, "¿Descartar cambios sin guardar?", "Cerrar bóveda", MessageBoxButtons.YesNo, MessageBoxIcon.Question, MessageBoxDefaultButton.Button2) == DialogResult.Yes; }
    protected override bool ProcessCmdKey(ref Message message, Keys keyData) {
        if (keyData != (Keys.Control | Keys.L)) return base.ProcessCmdKey(ref message, keyData);
        LockVault();
        return true;
    }
    void LockVault() {
        if (synchronizing || session == null || !CanClose()) return;
        var reopen = masterPhrase == null ? null : source;
        CloseVault();
        lockedPath = reopen;
        lockButton.Text = lockedPath == null ? "Bloquear bóveda" : "Desbloquear bóveda";
        status.Text = lockedPath == null ? "Bóveda cerrada." : "Bóveda bloqueada.";
    }
    void ToggleVaultLock() {
        if (lockedPath == null) { LockVault(); return; }
        var phrase = PhraseDialog("Desbloquear bóveda", false);
        if (phrase == null) return;
        var path = lockedPath;
        try { OpenPrivate(path, Encoding.UTF8.GetBytes(phrase)); }
        catch (IOException) {
            lockedPath = path;
            lockButton.Text = "Desbloquear bóveda";
            status.Text = "Bóveda bloqueada.";
            throw;
        }
    }
    void Stop() {
        if (session == null) return;
        try {
            if (!session.HasExited) session.Kill();
        } catch (System.ComponentModel.Win32Exception) {
            // The helper can exit between HasExited and Kill.
            if (!session.HasExited) throw;
        }
        session.Dispose();
        session = null;
    }
    void CloseVault() {
        Stop();
        lockedPath = null;
        lockButton.Text = "Bloquear bóveda";
        if (masterPhrase != null) Array.Clear(masterPhrase, 0, masterPhrase.Length);
        masterPhrase = null;
        dirty = false;
        source = null;
        entryRows.Clear();
        search.Clear();
        list.Items.Clear();
        status.Text = "Bóveda cerrada.";
    }
    void NewVault() {
        if (!CanClose()) return;
        var phrase = PhraseDialog("Frase maestra", true);
        if (phrase != null) OpenPrivate(null, Encoding.UTF8.GetBytes(phrase));
    }
    async void ImportJson() {
        try {
            using (var dialog = new OpenFileDialog { Filter = "Exportación personal de Bitwarden (*.json)|*.json" }) {
                if (dialog.ShowDialog(this) != DialogResult.OK || !CanClose()) return;
                if (MessageBox.Show(this, "Importa solo datos ficticios. EYRAX creará una bóveda nueva con el título, usuario, contraseña y primera URL de cada inicio de sesión compatible.",
                    "Importar JSON", MessageBoxButtons.OKCancel, MessageBoxIcon.Information, MessageBoxDefaultButton.Button2) != DialogResult.OK) return;
                var phrase = PhraseDialog("Frase maestra de la bóveda importada", true);
                if (phrase != null) await ImportJsonFile(dialog.FileName, phrase);
            }
        } catch (Exception error) {
            MessageBox.Show(this, error.Message, "EYRAX", MessageBoxButtons.OK, MessageBoxIcon.Warning);
        }
    }

    async Task ImportJsonFile(string path, string phrase) {
        Directory.CreateDirectory(work);
        var destination = Path.Combine(work, "importada-" + Guid.NewGuid().ToString("N") + ".eyrax");
        var master = Encoding.UTF8.GetBytes(phrase);
        try {
            string summary = null;
            await RunRecoveryInBackground("Importando credenciales…", () => {
                summary = ExecuteSync(Quote(path) + " " + Quote(destination), "", false, master, "eyrax-import.exe");
            });
            OpenPrivate(destination, (byte[])master.Clone());
            status.Text = summary;
        } finally { Array.Clear(master, 0, master.Length); }
    }

    void Browse() {
        using (var dialog = new OpenFileDialog { Filter = "Bóveda EYRAX (*.eyrax)|*.eyrax", InitialDirectory = work }) {
            if (dialog.ShowDialog(this) != DialogResult.OK || !CanClose()) return;
            var mode = MessageBox.Show(this, "¿Abrir con una frase maestra propia? Elige No para abrir una bóveda de demostración antigua.",
                "Abrir bóveda", MessageBoxButtons.YesNoCancel, MessageBoxIcon.Question);
            if (mode == DialogResult.No) Open(dialog.FileName);
            if (mode == DialogResult.Yes) {
                var phrase = PhraseDialog("Frase maestra", false);
                if (phrase != null) OpenPrivate(dialog.FileName, Encoding.UTF8.GetBytes(phrase));
            }
        }
    }
    static string Quote(string path) { return "\"" + path + "\""; }
    void Open(string path) { OpenPrivate(path, null); }
    void OpenPrivate(string path, byte[] phrase) {
        CloseVault();
        masterPhrase = phrase;
        try {
            Directory.CreateDirectory(work);
            source = path;
            target = Path.Combine(work, "boveda-" + Guid.NewGuid().ToString("N") + ".eyrax");
            var info = new ProcessStartInfo(engine, (phrase == null ? "" : "--privada ") + (path == null ? "" : Quote(path) + " ") + Quote(target)) {
                UseShellExecute = false, CreateNoWindow = true, RedirectStandardInput = true,
                RedirectStandardOutput = true, RedirectStandardError = true, StandardOutputEncoding = Encoding.UTF8,
                StandardErrorEncoding = Encoding.UTF8
            };
            session = Process.Start(info);
            if (phrase != null) {
                var input = session.StandardInput.BaseStream;
                input.Write(phrase, 0, phrase.Length);
                input.WriteByte(10);
                input.Flush();
            }
            Expect(phrase == null ? "Bóveda de demostración." : "Bóveda con frase maestra");
            Expect("Comandos:");
            RefreshEntries();
        }
        catch { CloseVault(); throw; }
    }
    void Send(string line) {
        Require();
        var bytes = Encoding.UTF8.GetBytes(line);
        try {
            var input = session.StandardInput.BaseStream;
            input.Write(bytes, 0, bytes.Length);
            input.WriteByte(10);
            input.Flush();
        } finally { Array.Clear(bytes, 0, bytes.Length); }
    }
    string Read() {
        var line = session.StandardOutput.ReadLine();
        if (line == null) throw new IOException("No se pudo abrir o continuar la bóveda. " + session.StandardError.ReadToEnd().Trim());
        return line;
    }
    string Expect(string prefix) {
        var line = Read();
        if (!line.StartsWith(prefix, StringComparison.Ordinal)) throw new IOException(line);
        return line.Substring(prefix.Length);
    }
    void RefreshEntries() {
        Send("lista");
        var revision = Expect("Revisión ");
        // The terminal has no list terminator. An unknown command returns a sentinel.
        Send("fin-lista");
        var rows = new List<string>();
        var line = Read();
        while (Regex.IsMatch(line, @"^\d+: ")) { rows.Add(line); line = Read(); }
        if (!line.StartsWith("Comando desconocido", StringComparison.Ordinal)) throw new IOException(line);
        entryRows.Clear();
        entryRows.AddRange(rows);
        FilterEntries();
        status.Text = "Revisión " + revision + (dirty ? "  ·  Cambios sin guardar" : "  ·  Datos ficticios");
    }
    void FilterEntries() {
        var previous = list.SelectedItem as string;
        var query = search.Text.Trim();
        var comparison = System.Globalization.CultureInfo.CurrentCulture.CompareInfo;
        const System.Globalization.CompareOptions options = System.Globalization.CompareOptions.IgnoreCase | System.Globalization.CompareOptions.IgnoreNonSpace;
        list.BeginUpdate();
        try {
            list.Items.Clear();
            foreach (var row in entryRows) {
                if (comparison.IndexOf(row, query, options) >= 0) list.Items.Add(row);
            }
            var index = previous == null ? -1 : list.Items.IndexOf(previous);
            if (list.Items.Count > 0) list.SelectedIndex = Math.Max(0, index);
        } finally { list.EndUpdate(); }
    }

    string Selected() {
        Require();
        if (list.SelectedItem == null) throw new InvalidOperationException("Selecciona una entrada.");
        return ((string)list.SelectedItem).Split(':')[0];
    }
    void Changed() { dirty = true; RefreshEntries(); }
    string[] Fields(string title, string[] labels, string[] values, int maxLength = 128) {
        using (var dialog = new Form { Text = title, StartPosition = FormStartPosition.CenterParent, ClientSize = new Size(460, 255), Font = Font, FormBorderStyle = FormBorderStyle.FixedDialog, MinimizeBox = false, MaximizeBox = false }) {
            var boxes = new TextBox[3];
            for (int i = 0; i < 3; ++i) {
                dialog.Controls.Add(new Label { Text = labels[i], Left = 20, Top = 12 + i * 63, Width = 400 });
                boxes[i] = new TextBox { Left = 20, Top = 35 + i * 63, Width = 420, MaxLength = maxLength, Text = values[i], AccessibleName = labels[i] };
                dialog.Controls.Add(boxes[i]);
            }
            var ok = new Button { Text = "Continuar", Left = 225, Top = 213, Width = 104, DialogResult = DialogResult.OK };
            var cancel = new Button { Text = "Cancelar", Left = 335, Top = 213, Width = 105, DialogResult = DialogResult.Cancel };
            dialog.Controls.Add(ok); dialog.Controls.Add(cancel);
            dialog.AcceptButton = ok; dialog.CancelButton = cancel;
            if (dialog.ShowDialog(this) != DialogResult.OK) return null;
            return Array.ConvertAll(boxes, box => box.Text);
        }
    }
    void ViewLogin() {
        var id = Selected();
        if (masterPhrase == null) throw new InvalidOperationException("Abre una bóveda con frase maestra propia para consultar una credencial.");
        Send("consultar " + id);
        var reader = new System.Web.Script.Serialization.JavaScriptSerializer();
        var fields = reader.Deserialize<string[]>(Expect("Credencial: "));
        ShowSharedFields("Credencial local", new[] { "Título", "Usuario", "URL", "Contraseña" }, fields, 3);
    }

    void EditLogin() {
        var id = Selected();
        if (masterPhrase == null) throw new InvalidOperationException("Abre una bóveda con frase maestra propia para editar.");
        Send("detalles " + id);
        var values = new System.Web.Script.Serialization.JavaScriptSerializer().Deserialize<string[]>(Expect("Credencial: "));
        var fields = Fields("Editar datos de la credencial", new[] { "Título", "Usuario", "URL" }, values, 1024);
        if (fields == null) return;
        if (string.IsNullOrWhiteSpace(fields[0]) || System.Linq.Enumerable.Any(fields,
            value => Encoding.UTF8.GetByteCount(value) > 1024 || System.Linq.Enumerable.Any(value, char.IsControl)))
            throw new InvalidOperationException("Introduce un título y usa hasta 1024 bytes por campo.");
        Send("editar " + id);
        Expect("Escribe título");
        foreach (var field in fields) Send(field);
        Expect("Revisión ");
        Changed();
    }

    void AddLogin() {
        Require();
        if (masterPhrase == null) throw new InvalidOperationException("Abre una bóveda con frase maestra propia para añadir una credencial ficticia.");
        using (var dialog = new Form { Text = "Nueva credencial ficticia", StartPosition = FormStartPosition.CenterParent, ClientSize = new Size(550, 300), Font = Font, FormBorderStyle = FormBorderStyle.FixedDialog, MinimizeBox = false, MaximizeBox = false }) {
            var title = SyncField(dialog, "Título", 12, false);
            var user = SyncField(dialog, "Usuario", 68, false);
            var url = SyncField(dialog, "URL", 124, false);
            var password = SyncField(dialog, "Contraseña", 180, true);
            var fields = new[] { title, user, url, password };
            foreach (var box in fields) box.MaxLength = 1024;
            var save = new Button { Text = "Añadir", Left = 300, Top = 250, Width = 110, DialogResult = DialogResult.OK };
            var cancel = new Button { Text = "Cancelar", Left = 420, Top = 250, Width = 110, DialogResult = DialogResult.Cancel };
            dialog.Controls.AddRange(new Control[] { save, cancel });
            dialog.AcceptButton = save;
            dialog.CancelButton = cancel;
            if (dialog.ShowDialog(this) != DialogResult.OK) return;
            foreach (var box in fields)
                if (Encoding.UTF8.GetByteCount(box.Text) > 1024 || System.Linq.Enumerable.Any(box.Text, char.IsControl))
                    throw new InvalidOperationException("Usa hasta 1024 bytes por campo y evita caracteres de control.");
            if (string.IsNullOrWhiteSpace(title.Text) || password.Text.Length == 0)
                throw new InvalidOperationException("Introduce un título y una contraseña.");
            Send("alta");
            Expect("Escribe título");
            foreach (var box in fields) Send(box.Text);
            Expect("Entrada ficticia ");
            Changed();
        }
    }
    void MoveEntry() {
        var id = Selected();
        var parts = Fields("Mover entrada", new[] {"Categoría", "Grupo", "Subgrupo"}, new[] {"Personal", "Demostración", "Pruebas"});
        if (parts == null) return;
        Send("mover " + id); Expect("Escribe categoría");
        foreach (var part in parts) Send(part);
        Expect("Revisión "); Changed();
    }
    void ReplacePassword() {
        var id = Selected();
        if (masterPhrase == null) throw new InvalidOperationException("Abre una bóveda con frase maestra propia para cambiar la contraseña.");
        var password = PhraseDialog("Nueva contraseña", true, 1);
        if (password == null) return;
        Send("reemplazar " + id);
        Expect("Escribe la nueva contraseña");
        Send(password);
        Expect("Escribe CONFIRMAR");
        var confirmed = ConfirmPasswordChange();
        Send(confirmed ? "CONFIRMAR" : "CANCELAR");
        if (confirmed) { Expect("Revisión "); Changed(); } else { Expect("Propuesta descartada."); }
    }

    bool ConfirmPasswordChange() {
        using (var dialog = new Form { Text = "Confirmar cambio de contraseña", StartPosition = FormStartPosition.CenterParent, ClientSize = new Size(460, 135), Font = Font, FormBorderStyle = FormBorderStyle.FixedDialog, MinimizeBox = false, MaximizeBox = false }) {
            var message = new Label { Text = "Confirma solo si ya cambiaste la contraseña en el sitio de prueba.", Left = 20, Top = 18, Width = 420, Height = 48 };
            var confirm = new Button { Text = "Confirmar cambio", Left = 170, Top = 84, Width = 145, DialogResult = DialogResult.OK };
            var cancel = new Button { Text = "Cancelar", Left = 325, Top = 84, Width = 115, DialogResult = DialogResult.Cancel };
            dialog.Controls.AddRange(new Control[] { message, confirm, cancel });
            dialog.AcceptButton = cancel;
            dialog.CancelButton = cancel;
            dialog.Shown += (sender, args) => cancel.Focus();
            return dialog.ShowDialog(this) == DialogResult.OK;
        }
    }

    void Propose() {
        var id = Selected();
        var parts = Fields("Generar contraseña ficticia", new[] {"Referencia 1", "Referencia 2", "Referencia 3"}, new[] {"Bosque", "Luna", "Río"});
        if (parts == null) return;
        int length;
        bool symbols;
        Send("politica " + id);
        var saved = new System.Web.Script.Serialization.JavaScriptSerializer().Deserialize<Dictionary<string, object>>(Expect("Política: "));
        using (var dialog = new Form { Text = "Reglas de la contraseña", StartPosition = FormStartPosition.CenterParent, ClientSize = new Size(460, 210), Font = Font, FormBorderStyle = FormBorderStyle.FixedDialog, MinimizeBox = false, MaximizeBox = false }) {
            dialog.Controls.Add(new Label { Text = "Longitud (20 a 64 caracteres)", Left = 20, Top = 16, Width = 280 });
            var size = new NumericUpDown { Minimum = 20, Maximum = 64, Value = (int)saved["length"], Left = 320, Top = 12, Width = 120, AccessibleName = "Longitud de contraseña" };
            var allowSymbols = new CheckBox { Text = "Permitir guion y guion bajo", Checked = (bool)saved["symbols"], Left = 20, Top = 60, AutoSize = true };
            dialog.Controls.Add(new Label { Text = "Se recordarán para esta entrada al confirmar la contraseña.", Left = 20, Top = 100, Width = 420, Height = 40 });
            var ok = new Button { Text = "Generar", Left = 220, Top = 160, Width = 105, DialogResult = DialogResult.OK };
            var cancel = new Button { Text = "Cancelar", Left = 335, Top = 160, Width = 105, DialogResult = DialogResult.Cancel };
            dialog.Controls.AddRange(new Control[] { size, allowSymbols, ok, cancel });
            dialog.AcceptButton = ok;
            dialog.CancelButton = cancel;
            if (dialog.ShowDialog(this) != DialogResult.OK) return;
            length = (int)size.Value;
            symbols = allowSymbols.Checked;
        }
        Send("proponer-politica " + id);
        Expect("Escribe longitud");
        Send(length.ToString(System.Globalization.CultureInfo.InvariantCulture) + (symbols ? " símbolos" : " alfanumérica"));
        Expect("Escribe tres referencias");
        foreach (var part in parts) Send(part);
        var proposal = Expect("Propuesta ficticia: "); Expect("Escribe CONFIRMAR");
        var continued = ShowSharedFields("Propuesta de contraseña", new[] { "Contraseña propuesta" }, new[] { proposal }, 0, true);
        var confirmed = continued && ConfirmPasswordChange();
        Send(confirmed ? "CONFIRMAR" : "CANCELAR");
        if (confirmed) { Expect("Revisión "); Changed(); } else { Expect("Propuesta descartada."); }
    }
    void ShowPasswordHistory() {
        var id = Selected();
        Send("historial " + id);
        var revisions = new System.Web.Script.Serialization.JavaScriptSerializer().Deserialize<long[]>(Expect("Historial: "));
        long? chosen = null;
        using (var dialog = new Form { Text = "Historial de contraseñas", StartPosition = FormStartPosition.CenterParent, ClientSize = new Size(550, 330), Font = Font, FormBorderStyle = FormBorderStyle.FixedDialog, MinimizeBox = false, MaximizeBox = false }) {
            var hint = new Label { Text = "Hasta 20 contraseñas anteriores. Elige una para revisar la propuesta.", Left = 20, Top = 15, Width = 510, Height = 45 };
            var rows = new ListBox { Left = 20, Top = 65, Width = 510, Height = 200, AccessibleName = "Revisiones de contraseñas anteriores" };
            for (var i = revisions.Length - 1; i >= 0; i--) rows.Items.Add("Sustituida en revisión " + revisions[i]);
            var review = new Button { Text = "Revisar", Left = 290, Top = 285, Width = 115, Enabled = false };
            var close = new Button { Text = "Cerrar", Left = 415, Top = 285, Width = 115, DialogResult = DialogResult.Cancel };
            rows.SelectedIndexChanged += (sender, args) => review.Enabled = rows.SelectedIndex >= 0;
            review.Click += (sender, args) => { chosen = revisions[revisions.Length - 1 - rows.SelectedIndex]; dialog.DialogResult = DialogResult.OK; };
            dialog.Controls.AddRange(new Control[] { hint, rows, review, close });
            dialog.AcceptButton = close; dialog.CancelButton = close;
            dialog.ShowDialog(this);
        }
        if (!chosen.HasValue) return;
        Send("proponer-historial " + id); Expect("Escribe la revisión histórica."); Send(chosen.Value.ToString(System.Globalization.CultureInfo.InvariantCulture));
        var password = Expect("Propuesta ficticia: "); Expect("Escribe CONFIRMAR");
        var continued = ShowSharedFields("Propuesta de contraseña", new[] { "Contraseña anterior" }, new[] { password }, 0, true);
        var confirmed = continued && ConfirmPasswordChange();
        Send(confirmed ? "CONFIRMAR" : "CANCELAR");
        if (confirmed) { Expect("Revisión "); Changed(); } else { Expect("Propuesta descartada."); }
    }
    void Remove() {
        var id = Selected();
        if (MessageBox.Show(this, "¿Enviar la entrada a la papelera cifrada? Podrás restaurarla.", "Quitar entrada", MessageBoxButtons.YesNo, MessageBoxIcon.Question, MessageBoxDefaultButton.Button2) != DialogResult.Yes) return;
        Send("borrar " + id); Expect("Escribe BORRAR"); Send("BORRAR"); Expect("Revisión "); Changed();
    }
    void ShowTrash() {
        Require();
        Send("papelera"); Expect("Papelera revisión "); Send("fin-lista");
        using (var dialog = new Form { Text = "Papelera cifrada", StartPosition = FormStartPosition.CenterParent, ClientSize = new Size(550, 310), Font = Font, MinimizeBox = false, MaximizeBox = false, FormBorderStyle = FormBorderStyle.FixedDialog }) {
            var rows = new ListBox { Left = 20, Top = 20, Width = 510, Height = 220, HorizontalScrollbar = true, AccessibleName = "Entradas en la papelera" };
            var line = Read();
            while (Regex.IsMatch(line, @"^\d+: ")) { rows.Items.Add(line); line = Read(); }
            if (!line.StartsWith("Comando desconocido", StringComparison.Ordinal)) throw new IOException(line);
            var restore = new Button { Text = "Restaurar", Left = 290, Top = 260, Width = 115, Enabled = false };
            var close = new Button { Text = "Cerrar", Left = 415, Top = 260, Width = 115, DialogResult = DialogResult.Cancel };
            rows.SelectedIndexChanged += (sender, args) => restore.Enabled = rows.SelectedItem != null;
            restore.Click += (sender, args) => {
                try {
                    RestoreTrashEntry(((string)rows.SelectedItem).Split(':')[0]);
                    dialog.DialogResult = DialogResult.OK;
                } catch (Exception error) { MessageBox.Show(dialog, error.Message, "Restaurar", MessageBoxButtons.OK, MessageBoxIcon.Warning); }
            };
            dialog.Controls.AddRange(new Control[] { rows, restore, close });
            dialog.AcceptButton = close; dialog.CancelButton = close;
            dialog.ShowDialog(this);
        }
    }
    void RestoreTrashEntry(string id) {
        Send("restaurar " + id); Expect("Revisión "); Changed();
    }
    void Save() {
        SaveSnapshot(null);
    }
    void SaveAs() {
        Require();
        using (var dialog = new SaveFileDialog { Filter = "Bóveda EYRAX (*.eyrax)|*.eyrax", DefaultExt = "eyrax", OverwritePrompt = false, InitialDirectory = source == null ? work : Path.GetDirectoryName(source) }) {
            if (dialog.ShowDialog(this) == DialogResult.OK) SaveSnapshot(dialog.FileName);
        }
    }
    void SaveSnapshot(string destination) {
        Require();
        if (destination == null) {
            Send("guardar");
        } else {
            Send("guardar-en");
            Expect("Escribe la ruta");
            Send(destination);
        }
        Expect("Revisión ");
        var saved = destination ?? target;
        OpenPrivate(saved, masterPhrase == null ? null : (byte[])masterPhrase.Clone());
        status.Text += "  ·  Guardada en " + Path.GetFileName(saved);
    }
    async void Backup() {
        try { await BackupDialog(); }
        catch (Exception error) {
            MessageBox.Show(this, error.Message, "EYRAX", MessageBoxButtons.OK, MessageBoxIcon.Warning);
        }
    }

    async Task BackupDialog() {
        Require();
        if (source == null || dirty) throw new InvalidOperationException("Guarda los cambios antes de exportar una copia.");
        using (var dialog = new SaveFileDialog { Filter = "Bóveda EYRAX (*.eyrax)|*.eyrax", DefaultExt = "eyrax", OverwritePrompt = false, FileName = "respaldo-" + Guid.NewGuid().ToString("N") + ".eyrax", InitialDirectory = work }) {
            if (dialog.ShowDialog(this) != DialogResult.OK) return;
            var phrase = RecoveryPhrase(true);
            if (phrase == null) return;
            await BackupFile(dialog.FileName, phrase);
            MessageBox.Show(this, "El respaldo cifrado se guardó en la ubicación elegida.",
                "Respaldo guardado", MessageBoxButtons.OK, MessageBoxIcon.Information);
        }
    }

    Task BackupFile(string destination, string phrase) {
        Require();
        if (source == null || dirty) throw new InvalidOperationException("Guarda los cambios antes de exportar una copia.");
        if (File.Exists(destination)) throw new IOException("Elige un nombre nuevo para el respaldo.");
        var path = source;
        var master = masterPhrase;
        return RunRecoveryInBackground("Exportando respaldo…",
            () => RunRecoveryWithMaster("respaldar", path, destination, phrase, master));
    }
    async void VerifyBackup() {
        try { await VerifyBackupDialog(); }
        catch (Exception error) {
            MessageBox.Show(this, error.Message, "EYRAX", MessageBoxButtons.OK, MessageBoxIcon.Warning);
        }
    }

    async Task VerifyBackupDialog() {
        using (var dialog = new OpenFileDialog { Filter = "Respaldo EYRAX (*.eyrax)|*.eyrax", InitialDirectory = work }) {
            if (dialog.ShowDialog(this) != DialogResult.OK) return;
            var phrase = RecoveryPhrase(false);
            if (phrase == null) return;
            await VerifyBackupFile(dialog.FileName, phrase);
            MessageBox.Show(this, "El archivo se pudo descifrar y autenticar con la frase indicada.",
                "Respaldo verificado", MessageBoxButtons.OK, MessageBoxIcon.Information);
        }
    }

    Task VerifyBackupFile(string path, string phrase) {
        return RunRecoveryInBackground("Verificando respaldo…", () => RunRecovery("verificar", path, null, phrase));
    }

    async Task RunRecoveryInBackground(string progress, Action operation) {
        var previousStatus = status.Text;
        synchronizing = true;
        foreach (Control control in Controls[0].Controls)
            if (control != status) control.Enabled = false;
        status.Text = progress;
        try { await Task.Run(operation); }
        finally {
            status.Text = previousStatus;
            foreach (Control control in Controls[0].Controls)
                if (control != status) control.Enabled = true;
            synchronizing = false;
        }
    }

    async void RestoreBackup() {
        try { await RestoreBackupDialog(); }
        catch (Exception error) {
            MessageBox.Show(this, error.Message, "EYRAX", MessageBoxButtons.OK, MessageBoxIcon.Warning);
        }
    }

    async Task RestoreBackupDialog() {
        Directory.CreateDirectory(work);
        using (var dialog = new OpenFileDialog { Filter = "Respaldo EYRAX (*.eyrax)|*.eyrax", InitialDirectory = work }) {
            if (dialog.ShowDialog(this) != DialogResult.OK || !CanClose()) return;
            var phrase = RecoveryPhrase(false);
            if (phrase == null) return;
            var newMaster = PhraseDialog("Nueva frase maestra", true);
            if (newMaster == null) return;
            await RestoreBackupFile(dialog.FileName, phrase, newMaster);
        }
    }

    async Task RestoreBackupFile(string path, string phrase, string newMaster) {
        var restored = Path.Combine(work, "restaurada-" + Guid.NewGuid().ToString("N") + ".eyrax");
        var bytes = Encoding.UTF8.GetBytes(newMaster);
        try {
            await RunRecoveryInBackground("Restaurando respaldo…",
                () => RunRecoveryWithMaster("restaurar", path, restored, phrase, bytes));
            OpenPrivate(restored, (byte[])bytes.Clone());
        } finally { Array.Clear(bytes, 0, bytes.Length); }
        status.Text += "  ·  Respaldo restaurado";
    }
    string RecoveryPhrase(bool confirm) { return PhraseDialog("Frase de recuperación", confirm); }
    string PhraseDialog(string title, bool confirm, int minimum = 16) {
        using (var dialog = new Form { Text = title, StartPosition = FormStartPosition.CenterParent, ClientSize = new Size(460, 220), Font = Font, FormBorderStyle = FormBorderStyle.FixedDialog, MinimizeBox = false, MaximizeBox = false }) {
            var label = new Label { Text = title + " de prueba", Left = 20, Top = 16, Width = 420 };
            var input = new TextBox { Left = 20, Top = 44, Width = 420, UseSystemPasswordChar = true, MaxLength = 1024, AccessibleName = title, TabIndex = 0 };
            var again = new TextBox { Left = 20, Top = 106, Width = 420, UseSystemPasswordChar = true, MaxLength = 1024, AccessibleName = "Repetir frase", TabIndex = 1 };
            var ok = new Button { Text = "Continuar", TabIndex = 2, Left = 220, Top = 166, Width = 105, DialogResult = DialogResult.OK };
            var cancel = new Button { Text = "Cancelar", TabIndex = 3, Left = 335, Top = 166, Width = 105, DialogResult = DialogResult.Cancel };
            dialog.Controls.AddRange(new Control[] { label, input });
            if (confirm) dialog.Controls.AddRange(new Control[] { new Label { Text = "Repetir frase", Left = 20, Top = 79, Width = 420 }, again });
            dialog.Controls.AddRange(new Control[] { ok, cancel });
            dialog.AcceptButton = ok;
            dialog.CancelButton = cancel;
            while (dialog.ShowDialog(this) == DialogResult.OK) {
                var length = Encoding.UTF8.GetByteCount(input.Text);
                if (length >= minimum && length <= 1024 && !System.Linq.Enumerable.Any(input.Text, char.IsControl) &&
                    (!confirm || input.Text == again.Text)) return input.Text;
                MessageBox.Show(this, "Usa de " + minimum + " a 1024 bytes, sin caracteres de control. Si se pide repetir, los campos deben coincidir.", "Entrada inválida");
            }
            return null;
        }
    }
    void RunRecovery(string action, string input, string output, string phrase) {
        RunRecoveryWithMaster(action, input, output, phrase, null);
    }
    void RunRecoveryWithMaster(string action, string input, string output, string phrase, byte[] master) {
        if (master != null) action += "-privada";
        var arguments = action + " " + Quote(input);
        if (output != null) arguments += " " + Quote(output);
        var info = new ProcessStartInfo(recoveryEngine, arguments) {
            UseShellExecute = false, CreateNoWindow = true, RedirectStandardInput = true,
            RedirectStandardError = true, StandardErrorEncoding = Encoding.UTF8
        };
        using (var child = Process.Start(info)) {
            var bytes = Encoding.UTF8.GetBytes(phrase + "\n");
            try {
                child.StandardInput.BaseStream.Write(bytes, 0, bytes.Length);
                if (master != null) {
                    child.StandardInput.BaseStream.Write(master, 0, master.Length);
                    child.StandardInput.BaseStream.WriteByte(10);
                }
                child.StandardInput.Close();
                child.ErrorDataReceived += (sender, args) => {};
                child.BeginErrorReadLine();
                WaitForRecovery(child, 60000);
                if (child.ExitCode != 0) throw new IOException(output == null
                    ? "No se pudo autenticar el respaldo. Comprueba el archivo y la frase."
                    : "No se pudo completar la recuperación. Comprueba la frase y que el destino sea nuevo.");
            } finally {
                Array.Clear(bytes, 0, bytes.Length);
            }
        }
    }

    static void WaitForRecovery(Process child, int timeoutMilliseconds) {
        if (child.WaitForExit(timeoutMilliseconds)) return;
        try { child.Kill(); }
        catch (System.ComponentModel.Win32Exception) {
            if (!child.HasExited) throw;
        }
        child.WaitForExit(timeoutMilliseconds);
        throw new IOException("Se agotó el tiempo del auxiliar de recuperación. Comprueba el estado del destino antes de reintentar.");
    }
    void ShareSelected() {
        var id = Selected();
        if (source == null || dirty) throw new InvalidOperationException("Guarda la bóveda antes de compartir una entrada.");
        if (MessageBox.Show(this, "La copia incluirá el usuario, la URL y la contraseña de la entrada seleccionada. ¿Continuar?",
            "Compartir entrada", MessageBoxButtons.YesNo, MessageBoxIcon.Question, MessageBoxDefaultButton.Button2) != DialogResult.Yes) return;
        using (var file = new SaveFileDialog { Filter = "Copia compartida (*.eyrax-share)|*.eyrax-share", DefaultExt = "eyrax-share", OverwritePrompt = false }) {
            if (file.ShowDialog(this) != DialogResult.OK) return;
            var code = ExportShared(id, file.FileName);
            ShowSharedFields("Entrada compartida", new[] { "Envía el código por un canal distinto al del archivo." }, new[] { code }, -1);
        }
    }

    string ExportShared(string id, string path) {
        var phrase = masterPhrase ?? Encoding.UTF8.GetBytes("eyrax-public-demo-only-2026");
        var code = ExecuteSync("exportar " + Quote(source) + " " + id + " " + Quote(path), "", false, phrase, "eyrax-share.exe");
        if (!ValidSyncKey(code)) throw new IOException("El auxiliar no devolvió un código de compartición válido.");
        return code;
    }

    void BrowseShared() {
        using (var file = new OpenFileDialog { Filter = "Copia compartida (*.eyrax-share)|*.eyrax-share" }) {
            if (file.ShowDialog(this) != DialogResult.OK) return;
            var code = PhraseDialog("Código de compartición", false);
            if (code == null) return;
            var fields = ReadShared(file.FileName, code);
            ShowSharedFields("Copia compartida de solo lectura", new[] { "Título", "Usuario", "URL", "Contraseña" }, fields, 3);
        }
    }

    string[] ReadShared(string path, string code) {
        if (!ValidSyncKey(code)) throw new InvalidOperationException("El código debe tener 64 caracteres hexadecimales.");
        var json = ExecuteSync("leer " + Quote(path), code + "\n", false, null, "eyrax-share.exe");
        return ParseSharedFields(json);
    }

    async void ManageShareInvitation(bool revoke) {
        try {
            var entry = "";
            if (!revoke) {
                entry = Selected();
                if (source == null || dirty) throw new InvalidOperationException("Guarda la bóveda antes de publicar.");
            }
            using (var dialog = new Form { Text = revoke ? "Revocar invitación" : "Publicar entrada seleccionada", StartPosition = FormStartPosition.CenterParent, ClientSize = new Size(550, revoke ? 230 : 345), Font = Font, FormBorderStyle = FormBorderStyle.FixedDialog, MinimizeBox = false, MaximizeBox = false }) {
                var origin = SyncField(dialog, "Servidor HTTPS", 12, false);
                var token = SyncField(dialog, "Token del propietario", 68, true);
                var id = SyncField(dialog, revoke ? "Identificador de la invitación" : "Identificador de la bóveda", 124, false);
                var recipient = revoke ? null : SyncField(dialog, "Identificador del invitado", 180, false);
                var hours = revoke ? null : new NumericUpDown { Minimum = 1, Maximum = 167, Value = 24, Left = 20, Top = 260, AccessibleName = "Vigencia en horas" };
                if (!revoke) {
                    dialog.Controls.Add(new Label { Text = "Vigencia en horas", Left = 20, Top = 236, Width = 510 });
                    dialog.Controls.Add(hours);
                }
                var ok = new Button { Text = revoke ? "Revocar" : "Publicar", Left = 300, Top = dialog.ClientSize.Height - 40, Width = 110, DialogResult = DialogResult.OK };
                var cancel = new Button { Text = "Cancelar", Left = 420, Top = ok.Top, Width = 110, DialogResult = DialogResult.Cancel };
                dialog.Controls.AddRange(new Control[] { ok, cancel });
                dialog.AcceptButton = ok;
                dialog.CancelButton = cancel;
                if (dialog.ShowDialog(this) != DialogResult.OK) return;
                var warning = revoke ? "¿Impedir nuevas descargas de esta invitación?" : "¿Compartir el usuario, la URL y la contraseña de la entrada seleccionada?";
                if (MessageBox.Show(this, warning, dialog.Text, MessageBoxButtons.YesNo, MessageBoxIcon.Question, MessageBoxDefaultButton.Button2) != DialogResult.Yes) return;
                var server = origin.Text.Trim();
                var accessToken = token.Text;
                var targetId = id.Text.Trim();
                var recipientId = revoke ? "" : recipient.Text.Trim();
                var expiry = revoke ? "" : DateTimeOffset.UtcNow.AddHours((double)hours.Value).ToString("o", System.Globalization.CultureInfo.InvariantCulture);
                var shareId = revoke ? targetId : Guid.NewGuid().ToString("D");
                synchronizing = true;
                Enabled = false;
                string code = null;
                try {
                    if (revoke) await Task.Run(() => RevokeShareInvitation(server, shareId, accessToken));
                    else code = await Task.Run(() => PublishShareInvitation(server, shareId, targetId, recipientId, entry, expiry, accessToken));
                } finally { Enabled = true; synchronizing = false; }
                if (revoke) status.Text = "Invitación revocada.";
                else ShowSharedFields("Invitación publicada", new[] { "Identificador para el invitado", "Envía el código por un canal separado" }, new[] { shareId, code }, -1);
            }
        } catch (Exception error) {
            MessageBox.Show(this, error.Message, "EYRAX", MessageBoxButtons.OK, MessageBoxIcon.Warning);
        }
    }

    string PublishShareInvitation(string origin, string id, string vault, string recipient, string entry, string expiry, string token) {
        var server = SyncServer(origin);
        var ids = TransferIds(vault, recipient);
        uint entryId;
        if (!uint.TryParse(entry, out entryId) || !ValidSyncToken(token)) throw new InvalidOperationException("Comprueba la entrada y el token.");
        var phrase = masterPhrase ?? Encoding.UTF8.GetBytes("eyrax-public-demo-only-2026");
        var code = ExecuteSync("publicar-compartida " + Quote(server.GetLeftPart(UriPartial.Authority)) + " " + Guid.ParseExact(id, "D").ToString("D") + " "
            + Quote(source) + " " + ids + " " + entryId.ToString() + " " + Quote(expiry), token + "\n", false, phrase);
        if (!ValidSyncKey(code)) throw new IOException("No se recibió el código de la invitación.");
        return code;
    }

    void RevokeShareInvitation(string origin, string id, string token) {
        var server = SyncServer(origin);
        Guid shareId;
        if (!Guid.TryParseExact(id, "D", out shareId) || shareId == Guid.Empty || !ValidSyncToken(token))
            throw new InvalidOperationException("Comprueba el identificador y el token.");
        ExecuteSync("revocar-compartida " + Quote(server.GetLeftPart(UriPartial.Authority)) + " " + shareId.ToString("D"), token + "\n", false);
    }

    async void BrowseShareInvitation() {
        try {
            using (var dialog = new Form { Text = "Abrir invitación de solo lectura", StartPosition = FormStartPosition.CenterParent, ClientSize = new Size(550, 310), Font = Font, FormBorderStyle = FormBorderStyle.FixedDialog, MinimizeBox = false, MaximizeBox = false }) {
                var origin = SyncField(dialog, "Servidor HTTPS", 12, false);
                var id = SyncField(dialog, "Identificador de la invitación", 68, false);
                var token = SyncField(dialog, "Token del invitado", 124, true);
                var code = SyncField(dialog, "Código de compartición (64 caracteres hexadecimales)", 180, true);
                var open = new Button { Text = "Abrir", Left = 300, Top = 254, Width = 110, DialogResult = DialogResult.OK };
                var cancel = new Button { Text = "Cancelar", Left = 420, Top = 254, Width = 110, DialogResult = DialogResult.Cancel };
                dialog.Controls.AddRange(new Control[] { open, cancel });
                dialog.AcceptButton = open;
                dialog.CancelButton = cancel;
                if (dialog.ShowDialog(this) != DialogResult.OK) return;
                var server = origin.Text.Trim();
                var shareId = id.Text.Trim();
                var accessToken = token.Text;
                var shareCode = code.Text;
                synchronizing = true;
                Enabled = false;
                string[] fields;
                try { fields = await Task.Run(() => ReadShareInvitation(server, shareId, accessToken, shareCode)); }
                finally { Enabled = true; synchronizing = false; }
                ShowSharedFields("Invitación de solo lectura", new[] { "Título", "Usuario", "URL", "Contraseña" }, fields, 3);
            }
        } catch (Exception error) {
            MessageBox.Show(this, error.Message, "EYRAX", MessageBoxButtons.OK, MessageBoxIcon.Warning);
        }
    }

    string[] ReadShareInvitation(string origin, string id, string token, string code) {
        var server = SyncServer(origin);
        Guid shareId;
        if (!Guid.TryParseExact(id, "D", out shareId) || shareId == Guid.Empty || !ValidSyncToken(token) || !ValidSyncKey(code))
            throw new InvalidOperationException("Comprueba el identificador, el token y el código de compartición.");
        var json = ExecuteSync("leer-compartida " + Quote(server.GetLeftPart(UriPartial.Authority)) + " " + shareId.ToString("D"),
            token + "\n" + code + "\n", false);
        return ParseSharedFields(json);
    }

    static string[] ParseSharedFields(string json) {
        var reader = new System.Web.Script.Serialization.JavaScriptSerializer();
        var fields = reader.Deserialize<Dictionary<string, string>>(json);
        return new[] { fields["title"], fields["username"], fields["url"], fields["password"] };
    }

    bool ShowSharedFields(string title, string[] labels, string[] values, int maskedIndex, bool proposal = false) {
        var bottom = 20 + labels.Length * 56;
        using (var dialog = new Form { Text = title, StartPosition = FormStartPosition.CenterParent, ClientSize = new Size(550, bottom + 62), Font = Font, FormBorderStyle = FormBorderStyle.FixedDialog, MinimizeBox = false, MaximizeBox = false }) {
            TextBox password = null;
            for (var i = 0; i < labels.Length; i++) {
                var box = SyncField(dialog, labels[i], 16 + 56 * i, i == maskedIndex);
                box.ReadOnly = true;
                box.Text = values[i];
                if (i == maskedIndex) password = box;
            }
            if (password != null) {
                var reveal = new CheckBox { Text = "Mostrar contraseña", Left = 20, Top = bottom, AutoSize = true };
                reveal.CheckedChanged += (sender, args) => password.UseSystemPasswordChar = !reveal.Checked;
                dialog.Controls.Add(reveal);
            }
            if (proposal) {
                var next = new Button { Text = "Continuar", Left = 300, Top = bottom, Width = 110, DialogResult = DialogResult.OK };
                dialog.Controls.Add(next);
            }
            var close = new Button { Text = proposal ? "Cancelar" : "Cerrar", Left = 420, Top = bottom, Width = 110, DialogResult = DialogResult.Cancel };
            dialog.Controls.Add(close);
            dialog.CancelButton = close;
            if (proposal) dialog.AcceptButton = close;
            return dialog.ShowDialog(this) == DialogResult.OK;
        }
    }

    async void AuditExposure() {
        try {
            RequirePrivateAudit();
            using (var dialog = new OpenFileDialog { Filter = "Catálogo SHA-1 (*.txt)|*.txt|Todos los archivos (*.*)|*.*" }) {
                if (dialog.ShowDialog(this) != DialogResult.OK) return;
                var findings = await AuditExposureFile(dialog.FileName);
                var summary = findings.Count == 0 ? "Sin coincidencias en el catálogo seleccionado." : string.Join("\r\n", findings);
                MessageBox.Show(this, summary, "Exposición de contraseñas", MessageBoxButtons.OK, MessageBoxIcon.Information);
            }
        } catch (Exception error) {
            MessageBox.Show(this, error.Message, "EYRAX", MessageBoxButtons.OK, MessageBoxIcon.Warning);
        }
    }

    void RequirePrivateAudit() {
        Require();
        if (masterPhrase == null) throw new InvalidOperationException("Abre una bóveda con frase maestra propia para comprobar la exposición.");
    }

    async Task<List<string>> AuditExposureFile(string path) {
        RequirePrivateAudit();
        var findings = new List<string>();
        await RunRecoveryInBackground("Comprobando exposición…", () => {
            Send("auditar-exposicion");
            Expect("Escribe la ruta del catálogo local.");
            Send(path);
            int count = int.Parse(Expect("Coincidencias: "));
            for (int i = 0; i < count; ++i) findings.Add(Read());
        });
        return findings;
    }

    void Audit() {
        Require();
        Send("auditar");
        int count = int.Parse(Expect("Hallazgos: "));
        var findings = new List<string>();
        for (int i = 0; i < count; ++i) findings.Add(Read());
        var summary = count == 0 ? "Sin contraseñas cortas o reutilizadas." : string.Join("\r\n", findings);
        MessageBox.Show(this, summary + "\r\n\r\nComprobación local de longitud y reutilización.", "Auditoría de contraseñas");
    }
    bool ConfigureTotp(string id) {
        using (var dialog = new Form { Text = "Configurar TOTP ficticio", StartPosition = FormStartPosition.CenterParent, ClientSize = new Size(460, 218), Font = Font, FormBorderStyle = FormBorderStyle.FixedDialog, MinimizeBox = false, MaximizeBox = false }) {
            var label = new Label { Text = "Semilla Base32 ficticia, sin signos de relleno", Left = 20, Top = 16, Width = 420 };
            var input = new TextBox { Left = 20, Top = 45, Width = 420, MaxLength = 205, UseSystemPasswordChar = true, AccessibleName = "Semilla Base32 ficticia" };
            var algorithmLabel = new Label { Text = "Algoritmo", Left = 20, Top = 85, Width = 190 };
            var digitsLabel = new Label { Text = "Dígitos", Left = 165, Top = 85, Width = 130 };
            var periodLabel = new Label { Text = "Periodo (segundos)", Left = 310, Top = 85, Width = 130 };
            var algorithm = new ComboBox { Left = 20, Top = 112, Width = 130, DropDownStyle = ComboBoxStyle.DropDownList, AccessibleName = "Algoritmo" };
            var digits = new ComboBox { Left = 165, Top = 112, Width = 130, DropDownStyle = ComboBoxStyle.DropDownList, AccessibleName = "Dígitos" };
            var period = new ComboBox { Left = 310, Top = 112, Width = 130, DropDownStyle = ComboBoxStyle.DropDownList, AccessibleName = "Periodo en segundos" };
            algorithm.Items.AddRange(new object[] { "SHA-1", "SHA-256", "SHA-512" });
            digits.Items.AddRange(new object[] { "6", "8" });
            algorithm.SelectedIndex = 0;
            digits.SelectedIndex = 0;
            period.Items.AddRange(new object[] { "15", "30", "60" });
            period.SelectedIndex = 1;
            var save = new Button { Text = "Aplicar", Left = 220, Top = 168, Width = 105, DialogResult = DialogResult.OK };
            var cancel = new Button { Text = "Cancelar", Left = 335, Top = 168, Width = 105, DialogResult = DialogResult.Cancel };
            dialog.Controls.AddRange(new Control[] { label, input, algorithmLabel, algorithm, digitsLabel, digits, periodLabel, period, save, cancel });
            dialog.AcceptButton = save;
            dialog.CancelButton = cancel;
            while (dialog.ShowDialog(this) == DialogResult.OK) {
                Send("totp-perfil " + id);
                Expect("Escribe el perfil");
                Send(new[] { "sha1", "sha256", "sha512" }[algorithm.SelectedIndex] + " " + digits.SelectedItem + " " + period.SelectedItem);
                Send(input.Text);
                var result = Read();
                if (result.StartsWith("Revisión ", StringComparison.Ordinal)) {
                    Changed();
                    return true;
                }
                MessageBox.Show(this, result, "Semilla inválida", MessageBoxButtons.OK, MessageBoxIcon.Warning);
            }
            return false;
        }
    }
    void Totp() {
        var id = Selected();
        Send("totp " + id);
        var response = Read();
        if (response == "la entrada no tiene TOTP configurado") {
            if (!ConfigureTotp(id)) return;
            Send("totp " + id);
            response = Read();
        }
        using (var dialog = new Form { Text = "TOTP ficticio", StartPosition = FormStartPosition.CenterParent, ClientSize = new Size(340, 150), Font = Font, FormBorderStyle = FormBorderStyle.FixedDialog, MinimizeBox = false, MaximizeBox = false })
        using (var timer = new Timer { Interval = 250 }) {
            var display = new Label { Left = 20, Top = 22, Width = 300, Height = 52, Font = Font };
            var close = new Button { Text = "Cerrar", Left = 220, Top = 98, Width = 100, DialogResult = DialogResult.Cancel };
            var remove = new Button { Text = "Quitar TOTP", Left = 20, Top = 98, Width = 112 };
            dialog.Controls.AddRange(new Control[] { display, close, remove });
            dialog.CancelButton = close;
            dialog.AcceptButton = close;
            display.Text = TotpDisplay(response);
            remove.Click += (sender, args) => {
                if (MessageBox.Show(dialog, "¿Quitar TOTP de la entrada seleccionada? Las copias anteriores conservan su configuración.", "Quitar TOTP", MessageBoxButtons.YesNo, MessageBoxIcon.Question, MessageBoxDefaultButton.Button2) != DialogResult.Yes) return;
                timer.Stop();
                dialog.DialogResult = DialogResult.Yes;
            };
            timer.Tick += (sender, args) => {
                try {
                    Send("totp " + id);
                    var updated = TotpDisplay(Read());
                    if (display.Text != updated) display.Text = updated;
                } catch {
                    timer.Stop();
                    display.Text = "Código no disponible. Cierra el cuadro y vuelve a intentarlo.";
                }
            };
            timer.Start();
            if (dialog.ShowDialog(this) == DialogResult.Yes) {
                Send("totp-quitar " + id);
                Expect("Revisión ");
                Changed();
            }
        }
    }
    static string TotpDisplay(string response) {
        var match = Regex.Match(response, @"^Código TOTP ficticio: ([0-9]{6}(?:[0-9]{2})?) \(([0-9]{1,2}) s\)$");
        if (!match.Success) throw new IOException(response);
        return "Código ficticio: " + match.Groups[1].Value + "\r\nCambia en " + match.Groups[2].Value + " s";
    }
}
