using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Globalization;
using System.IO;
using System.IO.Compression;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Security.Cryptography.X509Certificates;
using System.Threading.Tasks;
using System.Windows.Forms;
using Microsoft.Win32;

namespace StormTorrent.Installer;

public sealed class VolumetricButton : Button
{
    public Color PrimaryColor { get; set; } = Color.FromArgb(139, 92, 246);
    public Color SecondaryColor { get; set; } = Color.FromArgb(6, 182, 212);
    public bool IsPrimary { get; set; } = false;
    public bool IsDayTheme { get; set; } = false;
    private bool _hover = false;
    private bool _pressed = false;

    public VolumetricButton()
    {
        SetStyle(ControlStyles.AllPaintingInWmPaint | ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw | ControlStyles.UserPaint, true);
        FlatStyle = FlatStyle.Flat;
        FlatAppearance.BorderSize = 0;
        UseMnemonic = false;
        Cursor = Cursors.Hand;
    }

    protected override void OnMouseEnter(EventArgs e) { _hover = true; Invalidate(); base.OnMouseEnter(e); }
    protected override void OnMouseLeave(EventArgs e) { _hover = false; _pressed = false; Invalidate(); base.OnMouseLeave(e); }
    protected override void OnMouseDown(MouseEventArgs mevent) { _pressed = true; Invalidate(); base.OnMouseDown(mevent); }
    protected override void OnMouseUp(MouseEventArgs mevent) { _pressed = false; Invalidate(); base.OnMouseUp(mevent); }

    protected override void OnPaint(PaintEventArgs pevent)
    {
        var g = pevent.Graphics;
        g.SmoothingMode = SmoothingMode.AntiAlias;
        g.Clear(Parent?.BackColor ?? (IsDayTheme ? Color.FromArgb(241, 245, 249) : Color.FromArgb(13, 11, 24)));

        int offset = _pressed ? 2 : (_hover ? -1 : 0);
        Rectangle rect = new Rectangle(1, 2 + Math.Max(0, offset), Width - 3, Height - 5);
        using var path = InstallerForm.GetRoundedRectPath(rect, 9);

        if (!_pressed)
        {
            Rectangle shadowRect = new Rectangle(1, 4, Width - 3, Height - 5);
            using var shadowPath = InstallerForm.GetRoundedRectPath(shadowRect, 9);
            using var shadowBrush = new SolidBrush(IsDayTheme ? Color.FromArgb(32, 15, 23, 42) : Color.FromArgb(140, 0, 0, 0));
            g.FillPath(shadowBrush, shadowPath);
        }

        Color c1;
        Color c2;
        Color textFg;
        Color borderCol;
        if (IsPrimary)
        {
            c1 = PrimaryColor;
            c2 = Color.FromArgb(
                Math.Max(0, (int)(PrimaryColor.R * 0.78)),
                Math.Max(0, (int)(PrimaryColor.G * 0.78)),
                Math.Max(0, (int)(PrimaryColor.B * 0.85)));
            double lum = 0.299 * PrimaryColor.R + 0.587 * PrimaryColor.G + 0.114 * PrimaryColor.B;
            textFg = lum > 175 ? Color.FromArgb(15, 23, 42) : Color.White;
            borderCol = Color.FromArgb(_hover ? 175 : 105, 255, 255, 255);
        }
        else if (IsDayTheme)
        {
            c1 = _hover ? Color.FromArgb(241, 245, 249) : Color.White;
            c2 = _hover ? Color.FromArgb(226, 232, 240) : Color.FromArgb(238, 242, 249);
            textFg = Color.FromArgb(15, 23, 42);
            borderCol = _hover ? PrimaryColor : Color.FromArgb(148, 163, 184);
        }
        else
        {
            c1 = Color.FromArgb(_hover ? 52 : 38, _hover ? 42 : 31, _hover ? 90 : 68);
            c2 = Color.FromArgb(23, 19, 43);
            textFg = ForeColor;
            borderCol = Color.FromArgb(_hover ? 140 : 88, 255, 255, 255);
        }

        using (var grad = new LinearGradientBrush(rect, c1, c2, 135f))
        {
            g.FillPath(grad, path);
        }
        using (var topPen = new Pen(borderCol, 1.2f))
        {
            g.DrawPath(topPen, path);
        }

        var flags = TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter | TextFormatFlags.NoPrefix;
        if (RightToLeft == RightToLeft.Yes) flags |= TextFormatFlags.RightToLeft;
        TextRenderer.DrawText(g, Text, Font, rect, Enabled ? textFg : Color.FromArgb(148, 163, 184), flags);
    }
}

public sealed class StormCheckBox : CheckBox
{
    public Color AccentColor { get; set; } = Color.FromArgb(139, 92, 246);
    public bool IsDayTheme { get; set; } = false;
    private bool _hover = false;

    public StormCheckBox()
    {
        SetStyle(ControlStyles.AllPaintingInWmPaint | ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw | ControlStyles.UserPaint, true);
        AutoSize = false;
        Height = 34;
        Width = 382;
        UseMnemonic = false;
        Cursor = Cursors.Hand;
    }

    protected override void OnMouseEnter(EventArgs e) { _hover = true; Invalidate(); base.OnMouseEnter(e); }
    protected override void OnMouseLeave(EventArgs e) { _hover = false; Invalidate(); base.OnMouseLeave(e); }
    protected override void OnCheckedChanged(EventArgs e) { Invalidate(); base.OnCheckedChanged(e); }

    protected override void OnPaint(PaintEventArgs pevent)
    {
        var g = pevent.Graphics;
        g.SmoothingMode = SmoothingMode.AntiAlias;
        g.Clear(Parent?.BackColor ?? (IsDayTheme ? Color.FromArgb(241, 245, 249) : Color.FromArgb(13, 11, 24)));

        int boxSize = 16;
        int by = (Height - boxSize) / 2;
        bool rtl = RightToLeft == RightToLeft.Yes;
        var boxRect = rtl ? new Rectangle(Width - boxSize - 2, by, boxSize, boxSize) : new Rectangle(1, by, boxSize, boxSize);
        using var boxPath = InstallerForm.GetRoundedRectPath(boxRect, 3);

        // Solid accent square with zero checkmarks (STORM Law 27)
        if (Checked)
        {
            using var fill = new SolidBrush(AccentColor);
            g.FillPath(fill, boxPath);
            using var topPen = new Pen(Color.FromArgb(95, 255, 255, 255), 1f);
            g.DrawPath(topPen, boxPath);
        }
        else
        {
            Color bg = IsDayTheme ? Color.White : Color.FromArgb(24, 20, 44);
            Color border = _hover ? AccentColor : (IsDayTheme ? Color.FromArgb(100, 116, 139) : Color.FromArgb(148, 136, 188));
            using var fill = new SolidBrush(bg);
            g.FillPath(fill, boxPath);
            using var pen = new Pen(border, 1.5f);
            g.DrawPath(pen, boxPath);
        }

        int textW = Math.Max(10, Width - boxSize - 14);
        int textX = rtl ? 2 : boxSize + 10;
        var baseFlags = TextFormatFlags.NoPrefix | TextFormatFlags.WordBreak |
                        (rtl ? (TextFormatFlags.Right | TextFormatFlags.RightToLeft) : TextFormatFlags.Left);
        var measured = TextRenderer.MeasureText(g, Text, Font, new Size(textW, Height + 20), baseFlags);

        if (measured.Height <= Font.Height + 4)
        {
            var singleRect = new Rectangle(textX, 0, textW, Height);
            var singleFlags = TextFormatFlags.VerticalCenter | TextFormatFlags.SingleLine | TextFormatFlags.NoPrefix |
                              (rtl ? (TextFormatFlags.Right | TextFormatFlags.RightToLeft) : TextFormatFlags.Left);
            TextRenderer.DrawText(g, Text, Font, singleRect, ForeColor, singleFlags);
        }
        else
        {
            int ty = Math.Max(0, (Height - measured.Height) / 2);
            var wrapRect = new Rectangle(textX, ty, textW, Height - ty);
            TextRenderer.DrawText(g, Text, Font, wrapRect, ForeColor, baseFlags);
        }
    }
}

public sealed class StormComboBox : ComboBox
{
    private const int WM_PAINT = 0x000F;
    public Color AccentColor { get; set; } = Color.FromArgb(139, 92, 246);
    public Color ControlBgColor { get; set; } = Color.FromArgb(28, 24, 48);
    public Color BorderColor { get; set; } = Color.FromArgb(72, 60, 110);
    public bool IsDayTheme { get; set; } = false;
    private bool _hover = false;

    public StormComboBox()
    {
        DrawMode = DrawMode.OwnerDrawFixed;
        DropDownStyle = ComboBoxStyle.DropDownList;
        FlatStyle = FlatStyle.Flat;
        ItemHeight = 18;
        Cursor = Cursors.Hand;
    }

    protected override void OnMouseEnter(EventArgs e) { _hover = true; Invalidate(); base.OnMouseEnter(e); }
    protected override void OnMouseLeave(EventArgs e) { _hover = false; Invalidate(); base.OnMouseLeave(e); }
    protected override void OnGotFocus(EventArgs e) { Invalidate(); base.OnGotFocus(e); }
    protected override void OnLostFocus(EventArgs e) { Invalidate(); base.OnLostFocus(e); }

    protected override void OnDrawItem(DrawItemEventArgs e)
    {
        if (e.Index < 0 || e.Index >= Items.Count)
            return;

        bool isEditBox = (e.State & DrawItemState.ComboBoxEdit) != 0;
        bool isSelected = !isEditBox && (e.State & DrawItemState.Selected) != 0;

        Color bg = isSelected ? AccentColor : ControlBgColor;
        Color fg;
        if (isSelected)
        {
            double lum = 0.299 * AccentColor.R + 0.587 * AccentColor.G + 0.114 * AccentColor.B;
            fg = lum > 175 ? Color.FromArgb(15, 23, 42) : Color.White;
        }
        else
        {
            fg = ForeColor;
        }

        using (var bgBrush = new SolidBrush(bg))
        {
            e.Graphics.FillRectangle(bgBrush, e.Bounds);
        }

        string text = GetItemText(Items[e.Index]) ?? string.Empty;
        var textBounds = new Rectangle(e.Bounds.X + 6, e.Bounds.Y, Math.Max(4, e.Bounds.Width - 10), e.Bounds.Height);
        var flags = TextFormatFlags.VerticalCenter | TextFormatFlags.NoPrefix | TextFormatFlags.EndEllipsis | TextFormatFlags.Left;
        TextRenderer.DrawText(e.Graphics, text, Font, textBounds, fg, flags);
    }

    protected override void WndProc(ref Message m)
    {
        base.WndProc(ref m);
        if (m.Msg == WM_PAINT && IsHandleCreated)
        {
            using var g = Graphics.FromHwnd(Handle);
            g.SmoothingMode = SmoothingMode.AntiAlias;

            var btnRect = new Rectangle(Width - 20, 1, 19, Height - 2);
            using (var bgBrush = new SolidBrush(ControlBgColor))
            {
                g.FillRectangle(bgBrush, btnRect);
            }

            int cx = Width - 11;
            int cy = Height / 2 - 1;
            Point[] chevron =
            {
                new Point(cx - 4, cy - 1),
                new Point(cx, cy + 3),
                new Point(cx + 4, cy - 1)
            };
            Color arrowCol = (_hover || Focused || DroppedDown) ? AccentColor : ForeColor;
            using (var arrowPen = new Pen(arrowCol, 1.5f) { StartCap = LineCap.Round, EndCap = LineCap.Round, LineJoin = LineJoin.Round })
            {
                g.DrawLines(arrowPen, chevron);
            }

            Color border = (_hover || Focused || DroppedDown) ? AccentColor : BorderColor;
            using (var borderPen = new Pen(border, 1f))
            {
                g.DrawRectangle(borderPen, 0, 0, Width - 1, Height - 1);
            }
        }
    }
}

internal sealed record LangPack(
    string Code,
    string Endonym,
    bool Rtl,
    string Subtitle,
    string ModeTitle,
    string ModeStandard,
    string ModePortable,
    string PathTitle,
    string Browse,
    string DropHint,
    string OptionsTitle,
    string OptDesktop,
    string OptStartMenu,
    string OptFirewall,
    string OptLongPaths,
    string OptAssociate,
    string OptCert,
    string OptRunAfter,
    string Cancel,
    string CloseBtn,
    string Install,
    string DoneBtn,
    string StepStop,
    string StepCert,
    string StepExtract,
    string StepIntegrate,
    string StepLongPaths,
    string StepAssociate,
    string StepFirewall,
    string StepDone,
    string ErrPrefix,
    string UninstDone,
    string UninstTitle);

public sealed class InstallerForm : Form
{
    private const string AppDisplayName = "STORM TORRENT";
    private const string AppFolderName = "STORM TORRENT";
    private const string ExeName = "STORM TORRENT.exe";
    private const string UninstallExeName = "Uninstall.exe";
    private const string UninstallSubKey = @"Software\Microsoft\Windows\CurrentVersion\Uninstall\STORM_TORRENT";
    private const string LegacyUninstallSubKey = @"Software\Microsoft\Windows\CurrentVersion\Uninstall\STORM TORRENT";
    private const int BitTorrentPort = 51413;
    private const int WebRemotePort = 18090;

    private static readonly string AppVersion = ResolveAppVersion();
    private static readonly LangPack[] Languages = BuildLanguages();

    private Panel headerPanel = null!;
    private Panel picLogo = null!;
    private Panel bodyPanel = null!;
    private Panel bottomPanel = null!;
    private Label lblTitle = null!;
    private Label lblSubtitle = null!;
    private Label lblModeTitle = null!;
    private RadioButton rbStandard = null!;
    private RadioButton rbPortable = null!;
    private Label lblPathTitle = null!;
    private TextBox txtInstallPath = null!;
    private VolumetricButton btnBrowse = null!;
    private Label lblDropHint = null!;
    private Label lblOptionsTitle = null!;

    private StormCheckBox chkDesktop = null!;
    private StormCheckBox chkStartMenu = null!;
    private StormCheckBox chkFirewall = null!;
    private StormCheckBox chkLongPaths = null!;
    private StormCheckBox chkAssociate = null!;
    private StormCheckBox chkInstallCert = null!;
    private StormCheckBox chkRunAfter = null!;

    private StormComboBox cmbLang = null!;
    private StormComboBox cmbTheme = null!;
    private StormComboBox cmbAccent = null!;

    private ProgressBar progressBar = null!;
    private Label lblStatus = null!;
    private VolumetricButton btnCancel = null!;
    private VolumetricButton btnInstall = null!;

    private Bitmap? _headerLogoBitmap;
    private bool isInstalling = false;
    private bool isCompleted = false;
    private bool isDayTheme = false;
    private Color currentAccent = Color.FromArgb(139, 92, 246);
    private LangPack currentPack = Languages[1]; // en fallback
    private string? detectedInstallLocation;
    private readonly bool _autoInstall;

    [DllImport("shell32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern int SetCurrentProcessExplicitAppUserModelID(string appID);

    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern bool DeleteFileW(string lpFileName);

    [DllImport("dwmapi.dll", PreserveSig = true)]
    private static extern int DwmSetWindowAttribute(IntPtr hwnd, int attr, ref int attrValue, int attrSize);

    [DllImport("shell32.dll")]
    private static extern void DragAcceptFiles(IntPtr hwnd, bool fAccept);

    [DllImport("shell32.dll", CharSet = CharSet.Unicode)]
    private static extern uint DragQueryFile(IntPtr hDrop, uint iFile, System.Text.StringBuilder? lpszFile, int cch);

    [DllImport("shell32.dll")]
    private static extern void DragFinish(IntPtr hDrop);

    [DllImport("user32.dll", SetLastError = true)]
    private static extern bool ChangeWindowMessageFilterEx(IntPtr hWnd, uint message, uint action, IntPtr pChangeFilterStruct);

    [DllImport("user32.dll", SetLastError = true)]
    private static extern bool ChangeWindowMessageFilter(uint message, uint action);

    [DllImport("shell32.dll")]
    private static extern void SHChangeNotify(int wEventId, int uFlags, IntPtr dwItem1, IntPtr dwItem2);

    private const uint MSGFLT_ALLOW = 1;
    private const uint WM_DROPFILES = 0x0233;
    private const uint WM_COPYDATA = 0x004A;
    private const uint WM_COPYGLOBALDATA = 0x0049;
    private const int SHCNE_ASSOCCHANGED = 0x08000000;
    private const int SHCNF_IDLIST = 0x0000;

    private static string ResolveAppVersion()
    {
        var asm = Assembly.GetExecutingAssembly();
        var ver = asm.GetName().Version;
        if (ver != null && (ver.Major > 0 || ver.Minor > 0 || ver.Build > 0))
            return $"{ver.Major}.{ver.Minor}.{Math.Max(0, ver.Build)}";

        var info = asm.GetCustomAttribute<AssemblyInformationalVersionAttribute>()?.InformationalVersion;
        if (!string.IsNullOrWhiteSpace(info))
            return info.Split('+')[0].TrimStart('v', 'V');

        return "1.0.0";
    }

    private static LangPack[] BuildLanguages() => new[]
    {
        // Strictly invariant alphabetical order by native endonym (Law 42)
        new LangPack("de", "Deutsch", false,
            $"Installationsassistent - {AppVersion}",
            "Installationsmodus:",
            $"Standardinstallation in C:\\Program Files\\{AppFolderName}",
            "Portabler Modus (.portable und data/-Ordner, ohne Registry)",
            "Zielordner (Drag-and-Drop aus dem Explorer):",
            "Durchsuchen...",
            "Ziehen Sie einen beliebigen Ordner aus dem Windows-Explorer direkt in dieses Fenster",
            "Integrationsoptionen:",
            $"Desktop-Verknüpfung ({AppDisplayName}.lnk)",
            "Im Startmenü registrieren",
            $"Firewall-Ausnahmen (exe, {BitTorrentPort} TCP/UDP, {WebRemotePort} TCP)",
            "260-Zeichen-Limit aufheben (MAX_PATH)",
            $".torrent und magnet: mit {AppDisplayName} verknüpfen",
            "Zertifikat STORM SERTIFICATE (SIGNATURE)",
            $"{AppDisplayName} nach der Installation starten",
            "Abbrechen", "Schließen", "Installieren", "Fertig",
            "Laufende Prozesse werden beendet...",
            "Zertifikat STORM SERTIFICATE (SIGNATURE) wird registriert...",
            $"Dateien von {AppDisplayName} werden entpackt...",
            "Verknüpfungen und Windows-Registrierung werden erstellt...",
            "Windows-Pfadlimit (MAX_PATH) wird aufgehoben...",
            "Dateizuordnungen .torrent und magnet: werden registriert...",
            "Windows-Firewall-Regeln werden eingerichtet...",
            $"{AppDisplayName} wurde erfolgreich installiert!",
            "Fehler: ",
            $"{AppDisplayName} wurde erfolgreich deinstalliert.",
            $"{AppDisplayName} - Deinstallation"),

        new LangPack("en", "English", false,
            $"Setup Wizard - {AppVersion}",
            "Installation Mode:",
            $"Standard Installation to C:\\Program Files\\{AppFolderName}",
            "Portable Mode (Creates .portable and data/ folder, zero registry writes)",
            "Destination Folder (Drag-and-Drop from Explorer supported):",
            "Browse...",
            "Drag and drop any folder from Windows Explorer directly into this window",
            "System Integration Options:",
            $"Desktop Shortcut ({AppDisplayName}.lnk)",
            "Add to Windows Start Menu",
            $"Windows Firewall ({BitTorrentPort} TCP/UDP & {WebRemotePort} TCP)",
            "Remove 260-char limit (MAX_PATH / LongPathsEnabled)",
            $"Associate .torrent & magnet: with {AppDisplayName}",
            "Trust Certificate STORM SERTIFICATE (SIGNATURE)",
            $"Launch {AppDisplayName} after installation",
            "Cancel", "Close", "Install", "Done",
            "Stopping running processes...",
            "Registering STORM SERTIFICATE (SIGNATURE)...",
            $"Extracting {AppDisplayName} files...",
            "Creating shortcuts and Windows registration...",
            "Removing Windows MAX_PATH limit (LongPathsEnabled = 1)...",
            "Registering .torrent and magnet: associations...",
            "Configuring Windows Firewall rules...",
            $"{AppDisplayName} installed successfully!",
            "Error: ",
            $"{AppDisplayName} has been uninstalled.",
            $"{AppDisplayName} - Uninstall"),

        new LangPack("es", "Español", false,
            $"Asistente de instalación - {AppVersion}",
            "Modo de instalación:",
            $"Instalación estándar en C:\\Program Files\\{AppFolderName}",
            "Modo portátil (carpeta data/ y .portable, sin registro)",
            "Carpeta de destino (soporta arrastrar y soltar):",
            "Examinar...",
            "Arrastre cualquier carpeta desde el Explorador de Windows a esta ventana",
            "Opciones de integración:",
            $"Acceso directo en Escritorio ({AppDisplayName}.lnk)",
            "Añadir al menú Inicio de Windows",
            $"Firewall de Windows ({BitTorrentPort} TCP/UDP y {WebRemotePort} TCP)",
            "Eliminar límite de 260 caracteres (MAX_PATH)",
            $"Asociar .torrent y magnet: con {AppDisplayName}",
            "Registrar STORM SERTIFICATE (SIGNATURE)",
            $"Iniciar {AppDisplayName} al finalizar",
            "Cancelar", "Cerrar", "Instalar", "Listo",
            "Deteniendo procesos en ejecución...",
            "Registrando STORM SERTIFICATE (SIGNATURE)...",
            $"Extrayendo archivos de {AppDisplayName}...",
            "Creando accesos directos y registro en Windows...",
            "Eliminando límite MAX_PATH de Windows...",
            "Registrando asociaciones .torrent y magnet:...",
            "Configurando reglas del Firewall de Windows...",
            $"{AppDisplayName} se instaló correctamente.",
            "Error: ",
            $"{AppDisplayName} ha sido desinstalado.",
            $"{AppDisplayName} - Desinstalación"),

        new LangPack("fr", "Français", false,
            $"Assistant d'installation - {AppVersion}",
            "Mode d'installation :",
            $"Installation standard dans C:\\Program Files\\{AppFolderName}",
            "Mode portable (dossiers .portable et data/, sans registre)",
            "Dossier de destination (glisser-déposer pris en charge) :",
            "Parcourir...",
            "Glissez-déposez un dossier depuis l'Explorateur Windows dans cette fenêtre",
            "Options d'intégration :",
            $"Raccourci Bureau ({AppDisplayName}.lnk)",
            "Ajouter au menu Démarrer de Windows",
            $"Pare-feu Windows ({BitTorrentPort} TCP/UDP & {WebRemotePort} TCP)",
            "Lever la limite 260 caractères (MAX_PATH)",
            $"Associer .torrent et magnet: à {AppDisplayName}",
            "Certificat STORM SERTIFICATE (SIGNATURE)",
            $"Lancer {AppDisplayName} après l'installation",
            "Annuler", "Fermer", "Installer", "Terminé",
            "Arrêt des processus en cours...",
            "Enregistrement de STORM SERTIFICATE (SIGNATURE)...",
            $"Extraction des fichiers de {AppDisplayName}...",
            "Création des raccourcis et inscription Windows...",
            "Suppression de la limite MAX_PATH de Windows...",
            "Enregistrement des associations .torrent et magnet:...",
            "Configuration des règles du Pare-feu Windows...",
            $"{AppDisplayName} a été installé avec succès !",
            "Erreur : ",
            $"{AppDisplayName} a été désinstallé.",
            $"{AppDisplayName} - Désinstallation"),

        new LangPack("it", "Italiano", false,
            $"Procedura d'installazione - {AppVersion}",
            "Modalità d'installazione:",
            $"Installazione standard in C:\\Program Files\\{AppFolderName}",
            "Modalità portatile (.portable e cartella data/, senza registro)",
            "Cartella di destinazione (drag-and-drop supportato):",
            "Sfoglia...",
            "Trascina una cartella da Esplora file direttamente in questa finestra",
            "Opzioni di integrazione:",
            $"Collegamento Desktop ({AppDisplayName}.lnk)",
            "Aggiungi al menu Start di Windows",
            $"Windows Firewall ({BitTorrentPort} TCP/UDP e {WebRemotePort} TCP)",
            "Rimuovi limite 260 caratteri (MAX_PATH)",
            $"Associa .torrent e magnet: a {AppDisplayName}",
            "Certificato STORM SERTIFICATE (SIGNATURE)",
            $"Avvia {AppDisplayName} dopo l'installazione",
            "Annulla", "Chiudi", "Installa", "Fatto",
            "Arresto dei processi in esecuzione...",
            "Registrazione di STORM SERTIFICATE (SIGNATURE)...",
            $"Estrazione dei file di {AppDisplayName}...",
            "Creazione dei collegamenti e registrazione in Windows...",
            "Rimozione del limite MAX_PATH di Windows...",
            "Registrazione associazioni .torrent e magnet:...",
            "Configurazione delle regole di Windows Firewall...",
            $"{AppDisplayName} installato correttamente!",
            "Errore: ",
            $"{AppDisplayName} è stato disinstallato.",
            $"{AppDisplayName} - Disinstallazione"),

        new LangPack("pt-BR", "Português (Brasil)", false,
            $"Assistente de instalação - {AppVersion}",
            "Modo de instalação:",
            $"Instalação padrão em C:\\Program Files\\{AppFolderName}",
            "Modo portátil (.portable e pasta data/, sem registro)",
            "Pasta de destino (suporta arrastar e soltar):",
            "Procurar...",
            "Arraste qualquer pasta do Explorador do Windows para esta janela",
            "Opções de integração:",
            $"Atalho na Área de Trabalho ({AppDisplayName}.lnk)",
            "Adicionar ao menu Iniciar do Windows",
            $"Firewall do Windows ({BitTorrentPort} TCP/UDP e {WebRemotePort} TCP)",
            "Remover limite de 260 caracteres (MAX_PATH)",
            $"Associar .torrent e magnet: ao {AppDisplayName}",
            "Certificado STORM SERTIFICATE (SIGNATURE)",
            $"Iniciar {AppDisplayName} após a instalação",
            "Cancelar", "Fechar", "Instalar", "Concluído",
            "Encerrando processos em execução...",
            "Registrando STORM SERTIFICATE (SIGNATURE)...",
            $"Extraindo arquivos de {AppDisplayName}...",
            "Criando atalhos e registro no Windows...",
            "Removendo limite MAX_PATH do Windows...",
            "Registrando associações .torrent e magnet:...",
            "Configurando regras do Firewall do Windows...",
            $"{AppDisplayName} instalado com sucesso!",
            "Erro: ",
            $"{AppDisplayName} foi desinstalado.",
            $"{AppDisplayName} - Desinstalação"),

        new LangPack("vi", "Tiếng Việt", false,
            $"Trình cài đặt - {AppVersion}",
            "Chế độ cài đặt:",
            $"Cài đặt chuẩn vào C:\\Program Files\\{AppFolderName}",
            "Chế độ di động (.portable và thư mục data/, không ghi registry)",
            "Thư mục đích (hỗ trợ kéo và thả):",
            "Duyệt...",
            "Kéo và thả bất kỳ thư mục nào từ Windows Explorer vào cửa sổ này",
            "Tùy chọn tích hợp:",
            $"Lối tắt Màn hình nền ({AppDisplayName}.lnk)",
            "Thêm vào menu Start của Windows",
            $"Tường lửa Windows ({BitTorrentPort} TCP/UDP & {WebRemotePort} TCP)",
            "Gỡ giới hạn đường dẫn 260 ký tự (MAX_PATH)",
            $"Liên kết .torrent và magnet: với {AppDisplayName}",
            "Chứng chỉ STORM SERTIFICATE (SIGNATURE)",
            $"Mở {AppDisplayName} sau khi cài đặt",
            "Hủy", "Đóng", "Cài đặt", "Hoàn tất",
            "Đang dừng các tiến trình đang chạy...",
            "Đang đăng ký STORM SERTIFICATE (SIGNATURE)...",
            $"Đang giải nén tệp {AppDisplayName}...",
            "Đang tạo lối tắt và đăng ký Windows...",
            "Đang gỡ giới hạn MAX_PATH của Windows...",
            "Đang đăng ký liên kết .torrent và magnet:...",
            "Đang cấu hình quy tắc Tường lửa Windows...",
            $"Đã cài đặt {AppDisplayName} thành công!",
            "Lỗi: ",
            $"Đã gỡ cài đặt {AppDisplayName}.",
            $"{AppDisplayName} - Gỡ cài đặt"),

        new LangPack("be", "Беларуская", false,
            $"Майстар усталёўкі - {AppVersion}",
            "Рэжым усталёўкі:",
            $"Стандартная ўсталёўка ў C:\\Program Files\\{AppFolderName}",
            "Партатыўны рэжым (папка data/ і .portable, без рэестра)",
            "Папка прызначэння (падтрымліваецца Drag-and-Drop):",
            "Агляд...",
            "Перацягніце любую папку з Правадніка Windows прама ў гэтае акно",
            "Параметры інтэграцыі:",
            $"Ярлык на Працоўным стале ({AppDisplayName}.lnk)",
            "Дадаць у меню Пуск Windows",
            $"Брандмаўэр Windows ({BitTorrentPort} TCP/UDP і {WebRemotePort} TCP)",
            "Зняць ліміт шляху 260 сімвалаў (MAX_PATH)",
            $"Асацыяваць .torrent і magnet: з {AppDisplayName}",
            "Сертыфікат STORM SERTIFICATE (SIGNATURE)",
            $"Запусціць {AppDisplayName} пасля ўсталёўкі",
            "Адмена", "Закрыць", "Усталяваць", "Гатова",
            "Спыненне запушчаных працэсаў...",
            "Рэгістрацыя сертыфіката STORM SERTIFICATE (SIGNATURE)...",
            $"Распакоўка файлаў {AppDisplayName}...",
            "Стварэнне ярлыкоў і рэгістрацыя ў Windows...",
            "Зняцце абмежавання MAX_PATH Windows...",
            "Рэгістрацыя асацыяцый .torrent і magnet:...",
            "Налада правілаў Брандмаўэра Windows...",
            $"{AppDisplayName} паспяхова ўсталяваны!",
            "Памылка: ",
            $"{AppDisplayName} выдалены.",
            $"{AppDisplayName} - Выдаленне"),

        new LangPack("ru", "Русский", false,
            $"Мастер установки - {AppVersion}",
            "Режим установки:",
            $"Стандартная установка в C:\\Program Files\\{AppFolderName}",
            "Портативный режим (папка data/ и .portable, без реестра)",
            "Папка назначения (поддерживается Drag-and-Drop из Проводника):",
            "Обзор...",
            "Перетащите любую папку из Проводника Windows прямо в это окно",
            "Параметры интеграции:",
            $"Ярлык на Рабочем столе ({AppDisplayName}.lnk)",
            "Добавить в меню Пуск Windows",
            $"Брандмауэр Windows ({BitTorrentPort} TCP/UDP, {WebRemotePort} TCP)",
            "Снять лимит пути 260 символов (MAX_PATH)",
            $"Ассоциировать .torrent и magnet: с {AppDisplayName}",
            "Сертификат STORM SERTIFICATE (SIGNATURE)",
            $"Запустить {AppDisplayName} после завершения установки",
            "Отмена", "Закрыть", "Установить", "Готово",
            "Остановка запущенных процессов...",
            "Регистрация сертификата STORM SERTIFICATE (SIGNATURE)...",
            $"Распаковка файлов {AppDisplayName}...",
            "Создание ярлыков и регистрация в Windows...",
            "Снятие ограничения длины пути MAX_PATH...",
            "Регистрация ассоциаций .torrent и magnet:...",
            "Настройка правил Брандмауэра Windows...",
            $"{AppDisplayName} успешно установлен!",
            "Ошибка: ",
            $"{AppDisplayName} успешно удален.",
            $"{AppDisplayName} - Удаление"),

        new LangPack("uk", "Українська", false,
            $"Майстер встановлення - {AppVersion}",
            "Режим встановлення:",
            $"Стандартне встановлення в C:\\Program Files\\{AppFolderName}",
            "Портативний режим (папка data/ і .portable, без реєстру)",
            "Папка призначення (підтримується Drag-and-Drop):",
            "Огляд...",
            "Перетягніть будь-яку папку з Провідника Windows прямо в це вікно",
            "Параметри інтеграції:",
            $"Ярлик на Робочому столі ({AppDisplayName}.lnk)",
            "Додати в меню Пуск Windows",
            $"Брандмауер Windows ({BitTorrentPort} TCP/UDP, {WebRemotePort} TCP)",
            "Зняти ліміт шляху 260 символів (MAX_PATH)",
            $"Асоціювати .torrent і magnet: з {AppDisplayName}",
            "Сертифікат STORM SERTIFICATE (SIGNATURE)",
            $"Запустити {AppDisplayName} після встановлення",
            "Скасувати", "Закрити", "Встановити", "Готово",
            "Зупинка запущених процесів...",
            "Реєстрація сертифіката STORM SERTIFICATE (SIGNATURE)...",
            $"Розпакування файлів {AppDisplayName}...",
            "Створення ярлыків та реєстрація в Windows...",
            "Зняття обмеження MAX_PATH у Windows...",
            "Реєстрація асоціацій .torrent і magnet:...",
            "Налаштування правил Брандмауера Windows...",
            $"{AppDisplayName} успішно встановлено!",
            "Помилка: ",
            $"{AppDisplayName} успішно видалено.",
            $"{AppDisplayName} - Видалення"),

        new LangPack("ur", "اردو", true,
            $"سیٹ اپ وزرڈ - {AppVersion}",
            "تنصیب کا طریقہ:",
            $"معیاری تنصیب: C:\\Program Files\\{AppFolderName}",
            "پورٹ ایبل موڈ (.portable اور data/ فولڈر، رجسٹری کے بغیر)",
            "منزل فولڈر (ڈریگ اینڈ ڈراپ معاون):",
            "براؤز...",
            "ونڈوز ایکسپلورر سے کوئی بھی فولڈر براہ راست اس ونڈو میں کھینچ کر چھوڑیں",
            "انضمام کے اختیارات:",
            $"ڈیسک ٹاپ شارٹ کٹ ({AppDisplayName}.lnk)",
            "ونڈوز اسٹارٹ مینو میں شامل کریں",
            $"ونڈوز فائر وال ({BitTorrentPort} TCP/UDP, {WebRemotePort} TCP)",
            "260 حروف کی پابندی ختم کریں (MAX_PATH)",
            $".torrent اور magnet: کو {AppDisplayName} سے منسلک کریں",
            "سرٹیفکیٹ STORM SERTIFICATE (SIGNATURE)",
            $"تنصیب کے بعد {AppDisplayName} چلائیں",
            "منسوخ", "بند کریں", "انسٹال کریں", "مکمل",
            "چلنے والے عمل روکے جا رہے ہیں...",
            "STORM SERTIFICATE (SIGNATURE) رجسٹر کیا جا رہا ہے...",
            $"{AppDisplayName} کی فائلیں نکالی جا رہی ہیں...",
            "شارٹ کٹس اور ونڈوز اندراج بنایا جا رہا ہے...",
            "ونڈوز MAX_PATH حد ہٹائی جا رہی ہے...",
            ".torrent اور magnet: روابط رجسٹر کیے جا رہے ہیں...",
            "ونڈوز فائر وال اصول ترتیب دیے جا رہے ہیں...",
            $"{AppDisplayName} کامیابی سے انسٹال ہو گیا!",
            "خرابی: ",
            $"{AppDisplayName} کو کامیابی سے ہٹا دیا گیا۔",
            $"{AppDisplayName} - ان انسٹال"),

        new LangPack("ar", "العربية", true,
            $"معالج التثبيت - {AppVersion}",
            "وضع التثبيت:",
            $"تثبيت قياسي في C:\\Program Files\\{AppFolderName}",
            "الوضع المحمول (.portable ومجلد data/ بدون السجل)",
            "مجلد الوجهة (يدعم السحب والإفلات):",
            "استعراض...",
            "اسحب أي مجلد من مستكشف Windows وأفلته داخل هذه النافذة",
            "خيارات التكامل:",
            $"اختصار سطح المكتب ({AppDisplayName}.lnk)",
            "إضافة إلى قائمة ابدأ في Windows",
            $"جدار حماية Windows ({BitTorrentPort} TCP/UDP, {WebRemotePort} TCP)",
            "إزالة حد 260 حرفا للمسار (MAX_PATH)",
            $"ربط .torrent و magnet: مع {AppDisplayName}",
            "شهادة STORM SERTIFICATE (SIGNATURE)",
            $"تشغيل {AppDisplayName} بعد التثبيت",
            "إلغاء", "إغلاق", "تثبيت", "تم",
            "جارٍ إيقاف العمليات قيد التشغيل...",
            "جارٍ تسجيل STORM SERTIFICATE (SIGNATURE)...",
            $"جارٍ استخراج ملفات {AppDisplayName}...",
            "جارٍ إنشاء الاختصارات والتسجيل في Windows...",
            "جارٍ إزالة حد MAX_PATH في Windows...",
            "جارٍ تسجيل ارتباطات .torrent و magnet:...",
            "جارٍ إعداد قواعد جدار حماية Windows...",
            $"تم تثبيت {AppDisplayName} بنجاح!",
            "خطأ: ",
            $"تمت إزالة تثبيت {AppDisplayName}.",
            $"{AppDisplayName} - إزالة التثبيت"),

        new LangPack("hi", "हिन्दी", false,
            $"सेटअप विज़ार्ड - {AppVersion}",
            "इंस्टॉलेशन मोड:",
            $"मानक इंस्टॉलेशन (C:\\Program Files\\{AppFolderName})",
            "पोर्टेबल मोड (.portable और data/ फ़ोल्डर, बिना रजिस्ट्री)",
            "गंतव्य फ़ोल्डर (ड्रैग-एंड-ड्रॉप समर्थित):",
            "ब्राउज़...",
            "किसी भी फ़ोल्डर को सीधे इस विंडो में ड्रैग और ड्रॉप करें",
            "एकीकरण विकल्प:",
            $"डेस्कटॉप शॉर्टकट ({AppDisplayName}.lnk)",
            "Windows स्टार्ट मेनू में जोड़ें",
            $"Windows फ़ायरवॉल ({BitTorrentPort} TCP/UDP, {WebRemotePort} TCP)",
            "260-अक्षर पथ सीमा हटाएँ (MAX_PATH)",
            $".torrent व magnet: को {AppDisplayName} से जोड़ें",
            "प्रमाणपत्र STORM SERTIFICATE (SIGNATURE)",
            $"इंस्टॉलेशन के बाद {AppDisplayName} चलाएँ",
            "रद्द करें", "बंद करें", "इंस्टॉल करें", "पूर्ण",
            "चल रही प्रक्रियाएँ रोकी जा रही हैं...",
            "STORM SERTIFICATE (SIGNATURE) पंजीकृत हो रहा है...",
            $"{AppDisplayName} की फ़ाइलें निकाली जा रही हैं...",
            "शॉर्टकट और Windows पंजीकरण बनाया जा रहा है...",
            "Windows MAX_PATH सीमा हटाई जा रही है...",
            ".torrent और magnet: जुड़ाव पंजीकृत हो रहे हैं...",
            "Windows फ़ायरवॉल नियम सेट हो रहे हैं...",
            $"{AppDisplayName} सफलतापूर्वक इंस्टॉल हो गया!",
            "त्रुटि: ",
            $"{AppDisplayName} को सफलतापूर्वक हटा दिया गया।",
            $"{AppDisplayName} - अनइंस्टॉल"),

        new LangPack("bn", "বাংলা", false,
            $"সেটআপ উইজার্ড - {AppVersion}",
            "ইনস্টলেশন মোড:",
            $"স্ট্যান্ডার্ড ইনস্টলেশন (C:\\Program Files\\{AppFolderName})",
            "পোর্টেবল মোড (.portable ও data/ ফোল্ডার, রেজিস্ট্রি ছাড়া)",
            "গন্তব্য ফোল্ডার (ড্র্যাগ-অ্যান্ড-ড্রপ সমর্থিত):",
            "ব্রাউজ...",
            "Windows এক্সপ্লোরার থেকে যেকোনো ফোল্ডার এই উইন্ডোতে টেনে আনুন",
            "ইন্টিগ্রেশন বিকল্প:",
            $"ডেস্কটপ শর্টকাট ({AppDisplayName}.lnk)",
            "Windows স্টার্ট মেনুতে যোগ করুন",
            $"Windows ফায়ারওয়াল ({BitTorrentPort} TCP/UDP, {WebRemotePort} TCP)",
            "২৬০-অক্ষরের পথ সীমা সরান (MAX_PATH)",
            $".torrent ও magnet: যুক্ত করুন ({AppDisplayName})",
            "STORM SERTIFICATE (SIGNATURE) সনদ",
            $"ইনস্টল শেষে {AppDisplayName} চালু করুন",
            "বাতিল", "বন্ধ করুন", "ইনস্টল করুন", "সম্পন্ন",
            "চলমান প্রসেস বন্ধ করা হচ্ছে...",
            "STORM SERTIFICATE (SIGNATURE) নিবন্ধন করা হচ্ছে...",
            $"{AppDisplayName} ফাইল এক্সট্রাক্ট করা হচ্ছে...",
            "শর্টকাট ও Windows নিবন্ধন তৈরি করা হচ্ছে...",
            "Windows MAX_PATH সীমা অপসারণ করা হচ্ছে...",
            ".torrent ও magnet: অ্যাসোসিয়েশন নিবন্ধিত হচ্ছে...",
            "Windows ফায়ারওয়াল নিয়ম কনফিগার করা হচ্ছে...",
            $"{AppDisplayName} সফলভাবে ইনস্টল হয়েছে!",
            "ত্রুটি: ",
            $"{AppDisplayName} সফলভাবে আনইনস্টল হয়েছে।",
            $"{AppDisplayName} - আনইনস্টল"),

        new LangPack("ja", "日本語", false,
            $"セットアップウィザード - {AppVersion}",
            "インストールモード:",
            $"標準インストール (C:\\Program Files\\{AppFolderName})",
            "ポータブルモード (.portable と data/ を作成、レジストリ不使用)",
            "インストール先フォルダ (ドラッグ＆ドロップ対応):",
            "参照...",
            "Windows エクスプローラーからフォルダをこのウィンドウにドロップできます",
            "統合オプション:",
            $"デスクトップショートカット ({AppDisplayName}.lnk)",
            "Windows スタートメニューに追加",
            $"Windows ファイアウォール ({BitTorrentPort} TCP/UDP, {WebRemotePort} TCP)",
            "260文字のパス長制限を解除 (MAX_PATH)",
            $".torrent と magnet: を {AppDisplayName} に関連付け",
            "証明書 STORM SERTIFICATE (SIGNATURE)",
            $"完了後に {AppDisplayName} を起動",
            "キャンセル", "閉じる", "インストール", "完了",
            "実行中のプロセスを終了しています...",
            "STORM SERTIFICATE (SIGNATURE) を登録しています...",
            $"{AppDisplayName} のファイルを展開しています...",
            "ショートカットと Windows 登録を作成しています...",
            "Windows MAX_PATH 制限を解除しています...",
            ".torrent と magnet: の関連付けを登録しています...",
            "Windows ファイアウォール規則を設定しています...",
            $"{AppDisplayName} のインストールが完了しました！",
            "エラー: ",
            $"{AppDisplayName} をアンインストールしました。",
            $"{AppDisplayName} - アンインストール"),

        new LangPack("zh", "简体中文", false,
            $"安装向导 - {AppVersion}",
            "安装模式：",
            $"标准安装至 C:\\Program Files\\{AppFolderName}",
            "便携模式 (.portable 与 data/ 目录，不写注册表)",
            "目标文件夹（支持拖放）：",
            "浏览...",
            "可将任意文件夹从 Windows 资源管理器直接拖入此窗口",
            "系统集成选项：",
            $"创建桌面快捷方式 ({AppDisplayName}.lnk)",
            "添加到 Windows 开始菜单",
            $"Windows 防火墙例外 ({BitTorrentPort} TCP/UDP, {WebRemotePort} TCP)",
            "解除 260 字符路径限制 (MAX_PATH)",
            $"将 .torrent 与 magnet: 关联到 {AppDisplayName}",
            "注册统一证书 STORM SERTIFICATE (SIGNATURE)",
            $"安装完成后启动 {AppDisplayName}",
            "取消", "关闭", "安装", "完成",
            "正在停止运行中的进程...",
            "正在注册 STORM SERTIFICATE (SIGNATURE)...",
            $"正在解压 {AppDisplayName} 文件...",
            "正在创建快捷方式与 Windows 注册项...",
            "正在解除 Windows MAX_PATH 限制...",
            "正在注册 .torrent 与 magnet: 关联...",
            "正在配置 Windows 防火墙规则...",
            $"{AppDisplayName} 安装成功！",
            "错误: ",
            $"{AppDisplayName} 已卸载。",
            $"{AppDisplayName} - 卸载")
    };

    public InstallerForm(bool autoInstall = false)
    {
        _autoInstall = autoInstall;
        try { SetCurrentProcessExplicitAppUserModelID("STORM.TORRENT.INSTALLER"); } catch { }
        try
        {
            var selfPath = Environment.ProcessPath;
            if (!string.IsNullOrEmpty(selfPath))
                DeleteFileW(selfPath + ":Zone.Identifier");
        }
        catch { }

        detectedInstallLocation = DetectExistingInstall();
        LoadEmbeddedAssets();
        InitializeComponent();
        DetectAndApplyDefaultLanguage();
        ApplyTheme("MIDNIGHT");
        ApplyAccent(0);

        if (_autoInstall)
        {
            this.Shown += (s, e) => BtnInstall_Click(this, EventArgs.Empty);
        }
    }

    internal static string DetectOsLanguageCode()
    {
        var ui = CultureInfo.CurrentUICulture;
        string name = ui.Name ?? "";
        if (name.StartsWith("pt", StringComparison.OrdinalIgnoreCase)) return "pt-BR";
        string two = ui.TwoLetterISOLanguageName.ToLowerInvariant();
        foreach (var lp in Languages)
        {
            if (lp.Code.Equals(two, StringComparison.OrdinalIgnoreCase)) return lp.Code;
        }
        return "en";
    }

    internal static LangPack FindPack(string code)
    {
        foreach (var lp in Languages)
        {
            if (lp.Code.Equals(code, StringComparison.OrdinalIgnoreCase)) return lp;
        }
        return Languages[1]; // en
    }

    internal static string? DetectExistingInstall()
    {
        foreach (var subKey in new[] { UninstallSubKey, LegacyUninstallSubKey })
        {
            try
            {
                using var k = Registry.CurrentUser.OpenSubKey(subKey);
                var loc = k?.GetValue("InstallLocation") as string;
                if (!string.IsNullOrWhiteSpace(loc)) return loc.Trim();
            }
            catch { }
        }
        return null;
    }

    internal static string GetDefaultStandardPath(string? existing)
    {
        if (!string.IsNullOrWhiteSpace(existing)) return existing;
        return Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles), AppFolderName);
    }

    private void LoadEmbeddedAssets()
    {
        try
        {
            var asm = Assembly.GetExecutingAssembly();
            foreach (var name in asm.GetManifestResourceNames())
            {
                if (name.EndsWith("app.ico", StringComparison.OrdinalIgnoreCase))
                {
                    using var s = asm.GetManifestResourceStream(name);
                    if (s != null) this.Icon = new Icon(s);
                }
                else if (name.EndsWith("app_icon.png", StringComparison.OrdinalIgnoreCase))
                {
                    using var s = asm.GetManifestResourceStream(name);
                    if (s != null)
                    {
                        using var ms = new MemoryStream();
                        s.CopyTo(ms);
                        ms.Position = 0;
                        using var fullBmp = new Bitmap(ms);
                        var scaled = new Bitmap(56, 56);
                        using (var g = Graphics.FromImage(scaled))
                        {
                            g.InterpolationMode = InterpolationMode.HighQualityBicubic;
                            g.SmoothingMode = SmoothingMode.AntiAlias;
                            g.PixelOffsetMode = PixelOffsetMode.HighQuality;
                            g.DrawImage(fullBmp, 0, 0, 56, 56);
                        }
                        _headerLogoBitmap = scaled;
                    }
                }
            }
        }
        catch { }
    }

    protected override void OnHandleCreated(EventArgs e)
    {
        base.OnHandleCreated(e);
        try
        {
            int dark = isDayTheme ? 0 : 1;
            DwmSetWindowAttribute(this.Handle, 20, ref dark, sizeof(int));
            DragAcceptFiles(this.Handle, true);
            ChangeWindowMessageFilterEx(this.Handle, WM_DROPFILES, MSGFLT_ALLOW, IntPtr.Zero);
            ChangeWindowMessageFilterEx(this.Handle, WM_COPYDATA, MSGFLT_ALLOW, IntPtr.Zero);
            ChangeWindowMessageFilterEx(this.Handle, WM_COPYGLOBALDATA, MSGFLT_ALLOW, IntPtr.Zero);
            ChangeWindowMessageFilter(WM_DROPFILES, MSGFLT_ALLOW);
            ChangeWindowMessageFilter(WM_COPYDATA, MSGFLT_ALLOW);
            ChangeWindowMessageFilter(WM_COPYGLOBALDATA, MSGFLT_ALLOW);
        }
        catch { }
    }

    protected override void WndProc(ref Message m)
    {
        if (m.Msg == (int)WM_DROPFILES)
        {
            IntPtr hDrop = m.WParam;
            uint count = DragQueryFile(hDrop, 0xFFFFFFFF, null, 0);
            if (count > 0)
            {
                var sb = new System.Text.StringBuilder(1024);
                DragQueryFile(hDrop, 0, sb, sb.Capacity);
                string droppedPath = sb.ToString();
                if (!string.IsNullOrEmpty(droppedPath))
                {
                    if (File.Exists(droppedPath))
                        droppedPath = Path.GetDirectoryName(droppedPath) ?? droppedPath;
                    txtInstallPath.Text = Path.Combine(droppedPath, AppFolderName);
                }
            }
            DragFinish(hDrop);
            return;
        }
        base.WndProc(ref m);
    }

    public static GraphicsPath GetRoundedRectPath(Rectangle rect, int radius)
    {
        var path = new GraphicsPath();
        int d = radius * 2;
        path.AddArc(rect.X, rect.Y, d, d, 180, 90);
        path.AddArc(rect.Right - d, rect.Y, d, d, 270, 90);
        path.AddArc(rect.Right - d, rect.Bottom - d, d, d, 0, 90);
        path.AddArc(rect.X, rect.Bottom - d, d, d, 90, 90);
        path.CloseFigure();
        return path;
    }

    private void InitializeComponent()
    {
        this.Text = AppDisplayName;
        this.ClientSize = new Size(840, 580);
        this.StartPosition = FormStartPosition.CenterScreen;
        this.FormBorderStyle = FormBorderStyle.FixedDialog;
        this.MaximizeBox = false;
        this.AllowDrop = true;
        this.BackColor = Color.FromArgb(13, 11, 24);
        this.ForeColor = Color.FromArgb(248, 250, 252);
        this.Font = new Font("Segoe UI", 9.2f, FontStyle.Regular);

        headerPanel = new Panel
        {
            Location = new Point(0, 0),
            Size = new Size(840, 92),
            BackColor = Color.FromArgb(20, 16, 38)
        };
        headerPanel.Paint += (s, e) =>
        {
            using var p = new Pen(isDayTheme ? Color.FromArgb(203, 213, 225) : currentAccent, isDayTheme ? 1f : 1.5f);
            e.Graphics.DrawLine(p, 0, headerPanel.Height - 1, headerPanel.Width, headerPanel.Height - 1);
        };

        picLogo = new Panel
        {
            Location = new Point(20, 18),
            Size = new Size(56, 56),
            BackColor = Color.Transparent
        };
        picLogo.Paint += PicLogo_Paint;
        headerPanel.Controls.Add(picLogo);

        lblTitle = new Label
        {
            Text = AppDisplayName,
            Font = new Font("Segoe UI", 15.5f, FontStyle.Bold),
            ForeColor = Color.White,
            AutoSize = true,
            UseMnemonic = false,
            Location = new Point(88, 18)
        };
        headerPanel.Controls.Add(lblTitle);

        lblSubtitle = new Label
        {
            Text = $"Setup Wizard - {AppVersion}",
            Font = new Font("Segoe UI", 9.2f, FontStyle.Regular),
            ForeColor = currentAccent,
            AutoSize = true,
            UseMnemonic = false,
            Location = new Point(90, 48)
        };
        headerPanel.Controls.Add(lblSubtitle);

        cmbLang = new StormComboBox
        {
            Location = new Point(504, 16),
            Size = new Size(150, 24)
        };
        foreach (var lp in Languages) cmbLang.Items.Add(lp.Endonym);
        cmbLang.SelectedIndexChanged += (s, e) =>
        {
            int idx = Math.Clamp(cmbLang.SelectedIndex, 0, Languages.Length - 1);
            ApplyLanguage(Languages[idx]);
        };
        headerPanel.Controls.Add(cmbLang);

        cmbTheme = new StormComboBox
        {
            Location = new Point(662, 16),
            Size = new Size(156, 24)
        };
        cmbTheme.Items.AddRange(new object[]
        {
            "MIDNIGHT", "NIGHT", "DARK", "DAY", "FANTASY", "CYBERPUNK", "WARHAMMER 40K", "ELEMENTAL", "STORM"
        });
        cmbTheme.SelectedIndex = 0;
        cmbTheme.SelectedIndexChanged += (s, e) => ApplyTheme(cmbTheme.SelectedItem?.ToString() ?? "MIDNIGHT");
        headerPanel.Controls.Add(cmbTheme);

        cmbAccent = new StormComboBox
        {
            Location = new Point(504, 46),
            Size = new Size(314, 24)
        };
        cmbAccent.Items.AddRange(new object[]
        {
            "Violet (#8B5CF6)", "Cyan (#06B6D4)", "Electric Blue (#3B82F6)", "Royal Indigo (#6366F1)",
            "Teal Mint (#14B8A6)", "Emerald Green (#10B981)", "Neon Lime (#84CC16)", "Amber Gold (#F59E0B)",
            "Solar Orange (#F97316)", "Crimson Red (#EF4444)", "Rose Pink (#F43F5E)", "Magenta Fuchsia (#EC4899)",
            "Platinum Silver (#E2E8F0)"
        });
        cmbAccent.SelectedIndex = 0;
        cmbAccent.SelectedIndexChanged += (s, e) => ApplyAccent(cmbAccent.SelectedIndex);
        headerPanel.Controls.Add(cmbAccent);
        this.Controls.Add(headerPanel);

        bodyPanel = new Panel
        {
            Location = new Point(22, 102),
            Size = new Size(796, 408),
            BackColor = Color.Transparent
        };

        lblModeTitle = new Label
        {
            Font = new Font("Segoe UI", 9.8f, FontStyle.Bold),
            Location = new Point(0, 2),
            Size = new Size(792, 22),
            UseMnemonic = false
        };
        bodyPanel.Controls.Add(lblModeTitle);

        rbStandard = new RadioButton
        {
            Checked = true,
            Location = new Point(8, 26),
            Size = new Size(784, 24),
            UseMnemonic = false
        };
        rbStandard.CheckedChanged += Mode_CheckedChanged;
        bodyPanel.Controls.Add(rbStandard);

        rbPortable = new RadioButton
        {
            Checked = false,
            Location = new Point(8, 52),
            Size = new Size(784, 24),
            UseMnemonic = false
        };
        rbPortable.CheckedChanged += Mode_CheckedChanged;
        bodyPanel.Controls.Add(rbPortable);

        lblPathTitle = new Label
        {
            Font = new Font("Segoe UI", 9.8f, FontStyle.Bold),
            Location = new Point(0, 82),
            Size = new Size(792, 22),
            UseMnemonic = false
        };
        bodyPanel.Controls.Add(lblPathTitle);

        txtInstallPath = new TextBox
        {
            Text = GetDefaultStandardPath(detectedInstallLocation),
            Location = new Point(4, 107),
            Size = new Size(656, 28),
            BackColor = Color.FromArgb(22, 18, 42),
            ForeColor = Color.White,
            BorderStyle = BorderStyle.FixedSingle,
            Font = new Font("Consolas", 10f)
        };
        bodyPanel.Controls.Add(txtInstallPath);

        btnBrowse = new VolumetricButton
        {
            Location = new Point(668, 105),
            Size = new Size(124, 32),
            ForeColor = Color.White
        };
        btnBrowse.Click += BtnBrowse_Click;
        bodyPanel.Controls.Add(btnBrowse);

        lblDropHint = new Label
        {
            Font = new Font("Segoe UI", 8.6f, FontStyle.Italic),
            Location = new Point(4, 140),
            Size = new Size(788, 20),
            UseMnemonic = false
        };
        bodyPanel.Controls.Add(lblDropHint);

        lblOptionsTitle = new Label
        {
            Font = new Font("Segoe UI", 9.8f, FontStyle.Bold),
            Location = new Point(0, 166),
            Size = new Size(792, 22),
            UseMnemonic = false
        };
        bodyPanel.Controls.Add(lblOptionsTitle);

        // 7 checkboxes arranged cleanly in a 2-column grid (Zero overlap/clipping across all 16 languages)
        chkDesktop = new StormCheckBox { Checked = true, Location = new Point(8, 192), Size = new Size(382, 34) };
        chkStartMenu = new StormCheckBox { Checked = true, Location = new Point(406, 192), Size = new Size(386, 34) };
        chkFirewall = new StormCheckBox { Checked = true, Location = new Point(8, 228), Size = new Size(382, 34) };
        chkLongPaths = new StormCheckBox { Checked = true, Location = new Point(406, 228), Size = new Size(386, 34) };
        chkAssociate = new StormCheckBox { Checked = true, Location = new Point(8, 264), Size = new Size(382, 34) };
        chkInstallCert = new StormCheckBox { Checked = true, Location = new Point(406, 264), Size = new Size(386, 34) };
        chkRunAfter = new StormCheckBox { Checked = true, Location = new Point(8, 300), Size = new Size(784, 28) };
        bodyPanel.Controls.AddRange(new Control[]
        {
            chkDesktop, chkStartMenu, chkFirewall, chkLongPaths, chkAssociate, chkInstallCert, chkRunAfter
        });

        progressBar = new ProgressBar
        {
            Location = new Point(4, 340),
            Size = new Size(788, 14),
            Style = ProgressBarStyle.Continuous,
            Value = 0,
            Visible = false
        };
        bodyPanel.Controls.Add(progressBar);

        lblStatus = new Label
        {
            Text = "",
            Location = new Point(4, 360),
            Size = new Size(788, 26),
            Font = new Font("Segoe UI", 9f, FontStyle.Bold),
            UseMnemonic = false,
            Visible = false
        };
        bodyPanel.Controls.Add(lblStatus);
        this.Controls.Add(bodyPanel);

        bottomPanel = new Panel
        {
            Dock = DockStyle.Bottom,
            Height = 64,
            BackColor = Color.FromArgb(20, 16, 38)
        };

        btnCancel = new VolumetricButton
        {
            Location = new Point(516, 13),
            Size = new Size(130, 38),
            ForeColor = Color.White
        };
        btnCancel.Click += (s, e) => this.Close();
        bottomPanel.Controls.Add(btnCancel);

        btnInstall = new VolumetricButton
        {
            Location = new Point(658, 13),
            Size = new Size(160, 38),
            IsPrimary = true,
            ForeColor = Color.White,
            Font = new Font("Segoe UI", 9.8f, FontStyle.Bold)
        };
        btnInstall.Click += BtnInstall_Click;
        bottomPanel.Controls.Add(btnInstall);
        this.Controls.Add(bottomPanel);
    }

    private void PicLogo_Paint(object? sender, PaintEventArgs e)
    {
        var g = e.Graphics;
        g.SmoothingMode = SmoothingMode.AntiAlias;
        g.InterpolationMode = InterpolationMode.HighQualityBicubic;
        g.PixelOffsetMode = PixelOffsetMode.HighQuality;

        var rect = new Rectangle(0, 0, picLogo.Width, picLogo.Height);
        if (_headerLogoBitmap != null)
        {
            g.DrawImage(_headerLogoBitmap, rect);
        }
        else
        {
            using var iconPath = GetRoundedRectPath(new Rectangle(2, 2, picLogo.Width - 4, picLogo.Height - 4), 14);
            using var iconGrad = new LinearGradientBrush(rect, currentAccent, Color.FromArgb(6, 182, 212), 135f);
            g.FillPath(iconGrad, iconPath);
        }
    }

    private void DetectAndApplyDefaultLanguage()
    {
        string code = DetectOsLanguageCode();
        int idx = Array.FindIndex(Languages, l => l.Code.Equals(code, StringComparison.OrdinalIgnoreCase));
        if (idx < 0) idx = Array.FindIndex(Languages, l => l.Code == "en");
        cmbLang.SelectedIndex = idx;
        ApplyLanguage(Languages[idx]);
    }

    private void ApplyLanguage(LangPack lp)
    {
        currentPack = lp;
        var rtl = lp.Rtl ? RightToLeft.Yes : RightToLeft.No;
        lblSubtitle.Text = lp.Subtitle;
        lblModeTitle.Text = lp.ModeTitle;
        rbStandard.Text = lp.ModeStandard;
        rbPortable.Text = lp.ModePortable;
        lblPathTitle.Text = lp.PathTitle;
        btnBrowse.Text = lp.Browse;
        lblDropHint.Text = lp.DropHint;
        lblOptionsTitle.Text = lp.OptionsTitle;
        chkDesktop.Text = lp.OptDesktop;
        chkStartMenu.Text = lp.OptStartMenu;
        chkFirewall.Text = lp.OptFirewall;
        chkLongPaths.Text = lp.OptLongPaths;
        chkAssociate.Text = lp.OptAssociate;
        chkInstallCert.Text = lp.OptCert;
        chkRunAfter.Text = lp.OptRunAfter;
        btnCancel.Text = isCompleted ? lp.CloseBtn : lp.Cancel;
        btnInstall.Text = isCompleted ? lp.DoneBtn : lp.Install;

        // Mirror layout for RTL languages (ar, ur)
        if (lp.Rtl)
        {
            btnBrowse.Location = new Point(4, 105);
            txtInstallPath.Location = new Point(136, 107);
            chkDesktop.Location = new Point(406, 192);
            chkDesktop.Size = new Size(386, 34);
            chkStartMenu.Location = new Point(8, 192);
            chkStartMenu.Size = new Size(382, 34);
            chkFirewall.Location = new Point(406, 228);
            chkFirewall.Size = new Size(386, 34);
            chkLongPaths.Location = new Point(8, 228);
            chkLongPaths.Size = new Size(382, 34);
            chkAssociate.Location = new Point(406, 264);
            chkAssociate.Size = new Size(386, 34);
            chkInstallCert.Location = new Point(8, 264);
            chkInstallCert.Size = new Size(382, 34);
            btnInstall.Location = new Point(22, 13);
            btnCancel.Location = new Point(194, 13);
        }
        else
        {
            txtInstallPath.Location = new Point(4, 107);
            btnBrowse.Location = new Point(668, 105);
            chkDesktop.Location = new Point(8, 192);
            chkDesktop.Size = new Size(382, 34);
            chkStartMenu.Location = new Point(406, 192);
            chkStartMenu.Size = new Size(386, 34);
            chkFirewall.Location = new Point(8, 228);
            chkFirewall.Size = new Size(382, 34);
            chkLongPaths.Location = new Point(406, 228);
            chkLongPaths.Size = new Size(386, 34);
            chkAssociate.Location = new Point(8, 264);
            chkAssociate.Size = new Size(382, 34);
            chkInstallCert.Location = new Point(406, 264);
            chkInstallCert.Size = new Size(386, 34);
            btnCancel.Location = new Point(516, 13);
            btnInstall.Location = new Point(658, 13);
        }

        foreach (Control c in new Control[]
        {
            lblModeTitle, rbStandard, rbPortable, lblPathTitle, lblDropHint, lblOptionsTitle,
            chkDesktop, chkStartMenu, chkFirewall, chkLongPaths, chkAssociate, chkInstallCert, chkRunAfter,
            lblStatus, btnBrowse, btnCancel, btnInstall, lblSubtitle
        })
        {
            c.RightToLeft = rtl;
        }

        btnBrowse.Invalidate();
        btnCancel.Invalidate();
        btnInstall.Invalidate();
        foreach (var cb in new[] { chkDesktop, chkStartMenu, chkFirewall, chkLongPaths, chkAssociate, chkInstallCert, chkRunAfter })
            cb.Invalidate();
    }

    private void ApplyTheme(string theme)
    {
        isDayTheme = string.Equals(theme, "DAY", StringComparison.OrdinalIgnoreCase);

        (Color bg, Color hdr, Color fg, Color inputBg, Color borderCol) = theme switch
        {
            "NIGHT" => (Color.FromArgb(0, 0, 0), Color.FromArgb(6, 6, 9), Color.White, Color.FromArgb(14, 14, 20), Color.FromArgb(46, 46, 62)),
            "DARK" => (Color.FromArgb(17, 19, 24), Color.FromArgb(24, 28, 36), Color.White, Color.FromArgb(30, 35, 45), Color.FromArgb(60, 68, 84)),
            "DAY" => (Color.FromArgb(241, 245, 249), Color.FromArgb(226, 232, 240), Color.FromArgb(15, 23, 42), Color.White, Color.FromArgb(148, 163, 184)),
            "FANTASY" => (Color.FromArgb(14, 19, 36), Color.FromArgb(22, 30, 56), Color.FromArgb(254, 249, 195), Color.FromArgb(22, 30, 56), Color.FromArgb(64, 78, 120)),
            "CYBERPUNK" => (Color.FromArgb(11, 10, 16), Color.FromArgb(22, 16, 34), Color.FromArgb(252, 238, 9), Color.FromArgb(24, 18, 38), Color.FromArgb(74, 52, 108)),
            "WARHAMMER 40K" => (Color.FromArgb(12, 10, 8), Color.FromArgb(26, 19, 15), Color.FromArgb(254, 240, 138), Color.FromArgb(26, 19, 15), Color.FromArgb(88, 66, 48)),
            "ELEMENTAL" => (Color.FromArgb(9, 19, 24), Color.FromArgb(14, 30, 38), Color.White, Color.FromArgb(14, 30, 38), Color.FromArgb(44, 86, 104)),
            "STORM" => (Color.FromArgb(7, 5, 16), Color.FromArgb(16, 11, 36), Color.White, Color.FromArgb(18, 13, 40), Color.FromArgb(62, 48, 108)),
            _ => (Color.FromArgb(13, 11, 24), Color.FromArgb(20, 16, 38), Color.White, Color.FromArgb(24, 20, 44), Color.FromArgb(72, 60, 110))
        };

        this.BackColor = bg;
        headerPanel.BackColor = hdr;
        bottomPanel.BackColor = hdr;
        lblTitle.ForeColor = fg;
        lblModeTitle.ForeColor = fg;
        lblPathTitle.ForeColor = fg;
        lblOptionsTitle.ForeColor = fg;
        rbStandard.ForeColor = fg;
        rbPortable.ForeColor = fg;
        lblDropHint.ForeColor = isDayTheme ? Color.FromArgb(3, 105, 161) : Color.FromArgb(56, 189, 248);
        lblSubtitle.ForeColor = isDayTheme ? Color.FromArgb(71, 85, 105) : currentAccent;
        txtInstallPath.BackColor = inputBg;
        txtInstallPath.ForeColor = fg;

        Color cbBg = isDayTheme ? Color.White : inputBg;
        foreach (var cmb in new[] { cmbLang, cmbTheme, cmbAccent })
        {
            cmb.IsDayTheme = isDayTheme;
            cmb.ControlBgColor = cbBg;
            cmb.BorderColor = borderCol;
            cmb.BackColor = cbBg;
            cmb.ForeColor = fg;
            cmb.Invalidate();
        }

        foreach (var cb in new[] { chkDesktop, chkStartMenu, chkFirewall, chkLongPaths, chkAssociate, chkInstallCert, chkRunAfter })
        {
            cb.IsDayTheme = isDayTheme;
            cb.ForeColor = fg;
            cb.Invalidate();
        }

        if (isCompleted)
            lblStatus.ForeColor = isDayTheme ? Color.FromArgb(4, 120, 87) : Color.FromArgb(52, 211, 153);
        else
            lblStatus.ForeColor = isDayTheme ? Color.FromArgb(15, 23, 42) : Color.FromArgb(226, 232, 240);

        foreach (var btn in new[] { btnBrowse, btnCancel, btnInstall })
        {
            btn.IsDayTheme = isDayTheme;
            btn.ForeColor = isDayTheme ? Color.FromArgb(15, 23, 42) : Color.White;
            btn.Invalidate();
        }

        if (IsHandleCreated)
        {
            int dark = isDayTheme ? 0 : 1;
            try { DwmSetWindowAttribute(this.Handle, 20, ref dark, sizeof(int)); } catch { }
        }
        headerPanel.Invalidate();
        picLogo.Invalidate();
    }

    private void ApplyAccent(int index)
    {
        Color[] accents =
        {
            Color.FromArgb(139, 92, 246),  // Violet
            Color.FromArgb(6, 182, 212),   // Cyan
            Color.FromArgb(59, 130, 246),  // Electric Blue
            Color.FromArgb(99, 102, 241),  // Royal Indigo
            Color.FromArgb(20, 184, 166),  // Teal Mint
            Color.FromArgb(16, 185, 129),  // Emerald Green
            Color.FromArgb(132, 204, 22),  // Neon Lime
            Color.FromArgb(245, 158, 11),  // Amber Gold
            Color.FromArgb(249, 115, 22),  // Solar Orange
            Color.FromArgb(239, 68, 68),   // Crimson Red
            Color.FromArgb(244, 63, 94),   // Rose Pink
            Color.FromArgb(236, 72, 153),  // Magenta Fuchsia
            Color.FromArgb(226, 232, 240)  // Platinum Silver
        };
        currentAccent = accents[Math.Clamp(index, 0, accents.Length - 1)];
        btnInstall.PrimaryColor = currentAccent;
        btnBrowse.PrimaryColor = currentAccent;
        btnCancel.PrimaryColor = currentAccent;
        if (!isDayTheme) lblSubtitle.ForeColor = currentAccent;

        foreach (var cmb in new[] { cmbLang, cmbTheme, cmbAccent })
        {
            cmb.AccentColor = currentAccent;
            cmb.Invalidate();
        }
        foreach (var cb in new[] { chkDesktop, chkStartMenu, chkFirewall, chkLongPaths, chkAssociate, chkInstallCert, chkRunAfter })
        {
            cb.AccentColor = currentAccent;
            cb.Invalidate();
        }

        headerPanel.Invalidate();
        picLogo.Invalidate();
        btnInstall.Invalidate();
    }

    private void Mode_CheckedChanged(object? sender, EventArgs e)
    {
        if (isInstalling) return;
        if (rbPortable.Checked)
        {
            // Clean path without PORTABLE or version suffix (Law 44)
            txtInstallPath.Text = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, AppFolderName);
            chkDesktop.Checked = false;
            chkStartMenu.Checked = false;
            chkAssociate.Checked = false;
        }
        else
        {
            txtInstallPath.Text = GetDefaultStandardPath(detectedInstallLocation);
            chkDesktop.Checked = true;
            chkStartMenu.Checked = true;
            chkAssociate.Checked = true;
        }
    }

    private void BtnBrowse_Click(object? sender, EventArgs e)
    {
        if (isInstalling) return;
        using var fbd = new FolderBrowserDialog
        {
            Description = AppDisplayName,
            UseDescriptionForTitle = true
        };
        if (fbd.ShowDialog() == DialogResult.OK)
        {
            txtInstallPath.Text = Path.Combine(fbd.SelectedPath, AppFolderName);
        }
    }

    private async void BtnInstall_Click(object? sender, EventArgs e)
    {
        if (isCompleted)
        {
            this.Close();
            return;
        }
        if (isInstalling) return;
        isInstalling = true;
        btnInstall.Enabled = false;
        progressBar.Visible = true;
        lblStatus.Visible = true;
        lblStatus.ForeColor = isDayTheme ? Color.FromArgb(15, 23, 42) : Color.FromArgb(226, 232, 240);

        try
        {
            string targetDir = txtInstallPath.Text.Trim();
            if (string.IsNullOrEmpty(targetDir))
                targetDir = GetDefaultStandardPath(detectedInstallLocation);
            bool portable = rbPortable.Checked;

            lblStatus.Text = currentPack.StepStop;
            progressBar.Value = 10;
            await Task.Delay(60);

            var opts = new InstallOptions(
                targetDir,
                portable,
                chkDesktop.Checked,
                chkStartMenu.Checked,
                chkFirewall.Checked,
                chkLongPaths.Checked,
                chkAssociate.Checked,
                chkInstallCert.Checked);

            await Task.Run(() => PerformInstall(opts, (pct, stepKey) =>
            {
                if (!IsDisposed)
                {
                    this.Invoke(new Action(() =>
                    {
                        progressBar.Value = Math.Clamp(pct, 0, 100);
                        lblStatus.Text = stepKey switch
                        {
                            "cert" => currentPack.StepCert,
                            "extract" => currentPack.StepExtract,
                            "integrate" => currentPack.StepIntegrate,
                            "longpaths" => currentPack.StepLongPaths,
                            "associate" => currentPack.StepAssociate,
                            "firewall" => currentPack.StepFirewall,
                            _ => currentPack.StepStop
                        };
                    }));
                }
            }));

            string targetExe = Path.Combine(targetDir, ExeName);
            progressBar.Value = 100;
            lblStatus.ForeColor = isDayTheme ? Color.FromArgb(4, 120, 87) : Color.FromArgb(52, 211, 153);
            lblStatus.Text = currentPack.StepDone;
            isCompleted = true;
            btnInstall.Text = currentPack.DoneBtn;
            btnInstall.Enabled = true;
            btnCancel.Text = currentPack.CloseBtn;
            btnInstall.Invalidate();
            btnCancel.Invalidate();

            if (chkRunAfter.Checked && File.Exists(targetExe))
            {
                Process.Start(new ProcessStartInfo
                {
                    FileName = targetExe,
                    WorkingDirectory = targetDir,
                    UseShellExecute = true
                });
                await Task.Delay(350);
                this.Close();
            }
        }
        catch (Exception ex)
        {
            lblStatus.ForeColor = isDayTheme ? Color.FromArgb(190, 18, 60) : Color.FromArgb(244, 63, 94);
            lblStatus.Text = currentPack.ErrPrefix + ex.Message;
            btnInstall.Enabled = true;
            isInstalling = false;
        }
    }

    internal sealed record InstallOptions(
        string TargetDir,
        bool Portable,
        bool DesktopShortcut,
        bool StartMenuShortcut,
        bool FirewallRules,
        bool LongPaths,
        bool AssociateTorrent,
        bool InstallCert);

    internal static void PerformInstall(InstallOptions opts, Action<int, string>? onProgress = null)
    {
        Directory.CreateDirectory(opts.TargetDir);
        onProgress?.Invoke(10, "stop");

        foreach (var procName in new[] { "STORM TORRENT", "storm_torrent" })
        {
            foreach (var p in Process.GetProcessesByName(procName))
            {
                try { p.Kill(); p.WaitForExit(1500); } catch { }
            }
        }

        string targetExe = Path.Combine(opts.TargetDir, ExeName);
        string targetCer = Path.Combine(opts.TargetDir, "STORM_SERTIFICATE.cer");

        if (opts.InstallCert)
        {
            onProgress?.Invoke(22, "cert");
            ExtractResource("STORM_SERTIFICATE.cer", targetCer);
            if (File.Exists(targetCer))
            {
                InstallCertificateSilently(targetCer);
            }
        }

        onProgress?.Invoke(35, "extract");
        var asm = Assembly.GetExecutingAssembly();
        string fullTargetRoot = Path.GetFullPath(opts.TargetDir).TrimEnd(Path.DirectorySeparatorChar, Path.AltDirectorySeparatorChar) + Path.DirectorySeparatorChar;
        foreach (var name in asm.GetManifestResourceNames())
        {
            if (!name.EndsWith("Payload.zip", StringComparison.OrdinalIgnoreCase)) continue;
            using var s = asm.GetManifestResourceStream(name);
            if (s == null) continue;
            using var zip = new ZipArchive(s, ZipArchiveMode.Read);
            int total = Math.Max(1, zip.Entries.Count);
            int done = 0;
            foreach (var entry in zip.Entries)
            {
                string normalized = entry.FullName.Replace('/', Path.DirectorySeparatorChar);
                string outPath = Path.GetFullPath(Path.Combine(opts.TargetDir, normalized));
                if (!outPath.StartsWith(fullTargetRoot, StringComparison.OrdinalIgnoreCase))
                    continue;

                if (string.IsNullOrEmpty(entry.Name))
                {
                    Directory.CreateDirectory(outPath);
                    continue;
                }

                string? outDir = Path.GetDirectoryName(outPath);
                if (!string.IsNullOrEmpty(outDir))
                    Directory.CreateDirectory(outDir);

                try
                {
                    entry.ExtractToFile(outPath, overwrite: true);
                }
                catch (IOException)
                {
                    try
                    {
                        File.Move(outPath, outPath + ".old_storm", overwrite: true);
                        entry.ExtractToFile(outPath, overwrite: true);
                    }
                    catch { }
                }

                done++;
                onProgress?.Invoke(35 + (int)((float)done / total * 45), "extract");
            }
        }

        string assetsIco = Path.Combine(opts.TargetDir, "assets", "AppIcon.ico");
        string rootIco = Path.Combine(opts.TargetDir, "AppIcon.ico");
        string targetIco = File.Exists(assetsIco) ? assetsIco : rootIco;

        if (opts.Portable)
        {
            File.WriteAllText(Path.Combine(opts.TargetDir, ".portable"), "STORM TORRENT PORTABLE MODE\n");
            Directory.CreateDirectory(Path.Combine(opts.TargetDir, "data"));
        }

        try { DeleteFileW(targetExe + ":Zone.Identifier"); } catch { }

        onProgress?.Invoke(85, "integrate");
        if (opts.DesktopShortcut)
        {
            string desktop = Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory);
            CreateShortcut(Path.Combine(desktop, $"{AppDisplayName}.lnk"), targetExe, targetIco, AppDisplayName);
        }

        if (opts.StartMenuShortcut)
        {
            string programs = Environment.GetFolderPath(Environment.SpecialFolder.Programs);
            string startDir = Path.Combine(programs, AppFolderName);
            Directory.CreateDirectory(startDir);
            CreateShortcut(Path.Combine(programs, $"{AppDisplayName}.lnk"), targetExe, targetIco, AppDisplayName);
            CreateShortcut(Path.Combine(startDir, $"{AppDisplayName}.lnk"), targetExe, targetIco, AppDisplayName);
        }

        if (!opts.Portable)
        {
            RegisterUninstall(opts.TargetDir, targetExe, targetIco);
        }

        if (opts.LongPaths)
        {
            onProgress?.Invoke(90, "longpaths");
            EnableWindowsLongPaths();
        }

        if (opts.AssociateTorrent)
        {
            onProgress?.Invoke(94, "associate");
            RegisterTorrentAssociations(targetExe, targetIco);
        }

        if (opts.FirewallRules)
        {
            onProgress?.Invoke(97, "firewall");
            AddFirewallRules(targetExe, AppDisplayName);
        }

        if (opts.AssociateTorrent || opts.DesktopShortcut || opts.StartMenuShortcut)
        {
            SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, IntPtr.Zero, IntPtr.Zero);
        }
    }

    internal static void PerformUninstall(string installDir, bool silent)
    {
        var lp = FindPack(DetectOsLanguageCode());
        foreach (var pName in new[] { "STORM TORRENT", "storm_torrent" })
        {
            foreach (var p in Process.GetProcessesByName(pName))
            {
                try { p.Kill(); p.WaitForExit(1500); } catch { }
            }
        }

        RemoveFirewallRules(AppDisplayName);
        try
        {
            string desktopLnk = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory), $"{AppDisplayName}.lnk");
            if (File.Exists(desktopLnk)) File.Delete(desktopLnk);
        }
        catch { }

        try
        {
            string programs = Environment.GetFolderPath(Environment.SpecialFolder.Programs);
            string rootLnk = Path.Combine(programs, $"{AppDisplayName}.lnk");
            if (File.Exists(rootLnk)) File.Delete(rootLnk);
            string startDir = Path.Combine(programs, AppFolderName);
            if (Directory.Exists(startDir)) Directory.Delete(startDir, recursive: true);
        }
        catch { }

        foreach (var subKey in new[] { UninstallSubKey, LegacyUninstallSubKey })
        {
            try { Registry.CurrentUser.DeleteSubKeyTree(subKey, throwOnMissingSubKey: false); } catch { }
        }

        if (!string.IsNullOrWhiteSpace(installDir) && Directory.Exists(installDir))
        {
            string full = Path.GetFullPath(installDir);
            string psScript = $"Start-Sleep -Milliseconds 900; Remove-Item -LiteralPath '{full.Replace("'", "''")}' -Recurse -Force -ErrorAction SilentlyContinue";
            var psi = new ProcessStartInfo
            {
                FileName = "powershell.exe",
                UseShellExecute = false,
                CreateNoWindow = true,
                WindowStyle = ProcessWindowStyle.Hidden
            };
            psi.ArgumentList.Add("-NoProfile");
            psi.ArgumentList.Add("-WindowStyle");
            psi.ArgumentList.Add("Hidden");
            psi.ArgumentList.Add("-Command");
            psi.ArgumentList.Add(psScript);
            try { Process.Start(psi); } catch { }
        }

        SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, IntPtr.Zero, IntPtr.Zero);
        if (!silent)
        {
            MessageBox.Show(lp.UninstDone, lp.UninstTitle, MessageBoxButtons.OK, MessageBoxIcon.Information);
        }
    }

    private static void ExtractResource(string resName, string targetPath)
    {
        try
        {
            var asm = Assembly.GetExecutingAssembly();
            foreach (var n in asm.GetManifestResourceNames())
            {
                if (n.EndsWith(resName, StringComparison.OrdinalIgnoreCase))
                {
                    using var s = asm.GetManifestResourceStream(n);
                    if (s != null)
                    {
                        using var fs = File.Create(targetPath);
                        s.CopyTo(fs);
                    }
                    return;
                }
            }
        }
        catch { }
    }

    private static void InstallCertificateSilently(string certPath)
    {
        try
        {
            using var cert = X509CertificateLoader.LoadCertificateFromFile(certPath);
            using var store = new X509Store(StoreName.Root, StoreLocation.LocalMachine);
            store.Open(OpenFlags.ReadWrite);
            store.Add(cert);
        }
        catch { }
    }

    private static void RegisterUninstall(string targetDir, string targetExe, string targetIco)
    {
        try
        {
            string uninstExe = Path.Combine(targetDir, UninstallExeName);
            string selfExe = Environment.ProcessPath ?? "";
            if (!string.IsNullOrEmpty(selfExe) && File.Exists(selfExe) &&
                !Path.GetFullPath(selfExe).Equals(Path.GetFullPath(uninstExe), StringComparison.OrdinalIgnoreCase))
            {
                File.Copy(selfExe, uninstExe, overwrite: true);
            }

            using var key = Registry.CurrentUser.CreateSubKey(UninstallSubKey);
            if (key != null)
            {
                key.SetValue("DisplayName", AppDisplayName);
                key.SetValue("DisplayVersion", AppVersion);
                key.SetValue("Publisher", "STORM TEAM");
                key.SetValue("DisplayIcon", File.Exists(targetIco) ? $"{targetIco},0" : $"{targetExe},0");
                key.SetValue("InstallLocation", targetDir);
                key.SetValue("UninstallString", File.Exists(uninstExe) ? $"\"{uninstExe}\" --uninstall" : $"cmd.exe /c rmdir /s /q \"{targetDir}\"");
            }
        }
        catch { }
    }

    private static void EnableWindowsLongPaths()
    {
        try
        {
            using var key = Registry.LocalMachine.CreateSubKey(@"SYSTEM\CurrentControlSet\Control\FileSystem");
            key?.SetValue("LongPathsEnabled", 1, RegistryValueKind.DWord);
        }
        catch { }
    }

    private static void RegisterTorrentAssociations(string targetExe, string targetIco)
    {
        try
        {
            string iconVal = File.Exists(targetIco) ? $"{targetIco},0" : $"{targetExe},0";
            string cmdVal = $"\"{targetExe}\" \"%1\"";

            using (var k = Registry.CurrentUser.CreateSubKey(@"Software\Classes\magnet"))
            {
                k?.SetValue("", "URL:Magnet Protocol");
                k?.SetValue("URL Protocol", "");
            }
            using (var k = Registry.CurrentUser.CreateSubKey(@"Software\Classes\magnet\DefaultIcon"))
            {
                k?.SetValue("", iconVal);
            }
            using (var k = Registry.CurrentUser.CreateSubKey(@"Software\Classes\magnet\shell\open\command"))
            {
                k?.SetValue("", cmdVal);
            }

            const string progId = "STORMTORRENT.Torrent";
            using (var k = Registry.CurrentUser.CreateSubKey(@"Software\Classes\.torrent"))
            {
                k?.SetValue("", progId);
            }
            using (var k = Registry.CurrentUser.CreateSubKey($@"Software\Classes\{progId}"))
            {
                k?.SetValue("", "STORM TORRENT File");
            }
            using (var k = Registry.CurrentUser.CreateSubKey($@"Software\Classes\{progId}\DefaultIcon"))
            {
                k?.SetValue("", iconVal);
            }
            using (var k = Registry.CurrentUser.CreateSubKey($@"Software\Classes\{progId}\shell\open\command"))
            {
                k?.SetValue("", cmdVal);
            }
        }
        catch { }
    }

    private static void CreateShortcut(string shortcutPath, string targetExe, string iconPath, string description)
    {
        try
        {
            Type? shellType = Type.GetTypeFromProgID("WScript.Shell");
            if (shellType != null)
            {
                dynamic? shell = Activator.CreateInstance(shellType);
                if (shell != null)
                {
                    dynamic shortcut = shell.CreateShortcut(shortcutPath);
                    shortcut.TargetPath = targetExe;
                    shortcut.WorkingDirectory = Path.GetDirectoryName(targetExe) ?? "";
                    shortcut.Description = description;
                    shortcut.IconLocation = File.Exists(iconPath) ? $"{iconPath},0" : $"{targetExe},0";
                    shortcut.Save();
                }
            }
        }
        catch { }
    }

    private static void RunNetsh(params string[] args)
    {
        var psi = new ProcessStartInfo
        {
            FileName = "netsh",
            CreateNoWindow = true,
            UseShellExecute = false
        };
        foreach (var a in args) psi.ArgumentList.Add(a);
        using var p = Process.Start(psi);
        p?.WaitForExit(4000);
    }

    private static void AddFirewallRules(string exePath, string ruleName)
    {
        try
        {
            RemoveFirewallRules(ruleName);

            RunNetsh("advfirewall", "firewall", "add", "rule", $"name={ruleName}", "dir=in", "action=allow", $"program={exePath}", "enable=yes");
            RunNetsh("advfirewall", "firewall", "add", "rule", $"name={ruleName}", "dir=out", "action=allow", $"program={exePath}", "enable=yes");
            RunNetsh("advfirewall", "firewall", "add", "rule", $"name={ruleName} BitTorrent TCP/UDP", "dir=in", "action=allow", "protocol=TCP", $"localport={BitTorrentPort}", "enable=yes");
            RunNetsh("advfirewall", "firewall", "add", "rule", $"name={ruleName} BitTorrent TCP/UDP", "dir=in", "action=allow", "protocol=UDP", $"localport={BitTorrentPort}", "enable=yes");
            RunNetsh("advfirewall", "firewall", "add", "rule", $"name={ruleName} Web Remote", "dir=in", "action=allow", "protocol=TCP", $"localport={WebRemotePort}", "enable=yes");
        }
        catch { }
    }

    private static void RemoveFirewallRules(string ruleName)
    {
        try
        {
            RunNetsh("advfirewall", "firewall", "delete", "rule", $"name={ruleName}");
            RunNetsh("advfirewall", "firewall", "delete", "rule", $"name={ruleName} BitTorrent TCP/UDP");
            RunNetsh("advfirewall", "firewall", "delete", "rule", $"name={ruleName} Web Remote");
        }
        catch { }
    }

    [STAThread]
    public static void Main(string[] args)
    {
        bool uninstall = false;
        bool silent = false;
        bool autoInstall = false;
        foreach (var a in args)
        {
            if (string.Equals(a, "--uninstall", StringComparison.OrdinalIgnoreCase) ||
                string.Equals(a, "/uninstall", StringComparison.OrdinalIgnoreCase))
            {
                uninstall = true;
            }
            else if (string.Equals(a, "/S", StringComparison.OrdinalIgnoreCase) ||
                     string.Equals(a, "--silent", StringComparison.OrdinalIgnoreCase))
            {
                silent = true;
            }
            else if (string.Equals(a, "--auto", StringComparison.OrdinalIgnoreCase) ||
                     string.Equals(a, "/auto", StringComparison.OrdinalIgnoreCase))
            {
                autoInstall = true;
            }
        }

        if (uninstall)
        {
            string dir = DetectExistingInstall() ?? AppDomain.CurrentDomain.BaseDirectory;
            PerformUninstall(dir, silent);
            return;
        }

        if (silent)
        {
            string target = GetDefaultStandardPath(DetectExistingInstall());
            PerformInstall(new InstallOptions(target, false, true, true, true, true, true, true));
            return;
        }

        Application.EnableVisualStyles();
        Application.SetCompatibleTextRenderingDefault(false);
        Application.SetHighDpiMode(HighDpiMode.PerMonitorV2);
        Application.Run(new InstallerForm(autoInstall));
    }
}
