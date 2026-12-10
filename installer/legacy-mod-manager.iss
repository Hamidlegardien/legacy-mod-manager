; Installeur Inno Setup. Compilation : iscc /DAppVersion=0.2.1 installer\legacy-mod-manager.iss
; Options : /DExePath=<chemin de legacy-mod-manager.exe>  /DWebView2Setup=<chemin du bootstrapper WebView2>
#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef ExePath
  #define ExePath "..\src-tauri\target\release\legacy-mod-manager.exe"
#endif

[Setup]
AppId={{7D3C1E52-5B0A-4F7E-9A41-6C2E8B1F0D93}
AppName=Legacy Mod Manager
AppVersion={#AppVersion}
AppPublisher=Hamidlegardien
DefaultDirName={localappdata}\Legacy Mod Manager
DefaultGroupName=Legacy Mod Manager
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
SetupIconFile=..\src-tauri\icons\icon.ico
UninstallDisplayIcon={app}\legacy-mod-manager.exe
OutputDir=Output
OutputBaseFilename=Legacy-Mod-Manager-Setup-{#AppVersion}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "french"; MessagesFile: "compiler:Languages\French.isl"

[Tasks]
Name: "desktopicon"; Description: "Créer un raccourci sur le Bureau"; Flags: unchecked

[Files]
Source: "{#ExePath}"; DestDir: "{app}"; Flags: ignoreversion
#ifdef WebView2Setup
Source: "{#WebView2Setup}"; DestDir: "{tmp}"; Flags: deleteafterinstall; Check: NeedsWebView2
#endif

[Icons]
Name: "{group}\Legacy Mod Manager"; Filename: "{app}\legacy-mod-manager.exe"
Name: "{autodesktop}\Legacy Mod Manager"; Filename: "{app}\legacy-mod-manager.exe"; Tasks: desktopicon

[Run]
#ifdef WebView2Setup
Filename: "{tmp}\MicrosoftEdgeWebview2Setup.exe"; Parameters: "/silent /install"; StatusMsg: "Installation de WebView2…"; Check: NeedsWebView2
#endif
; Lancement normal en fin d'installation, et automatique après une mise à jour silencieuse.
Filename: "{app}\legacy-mod-manager.exe"; Description: "Lancer Legacy Mod Manager"; Flags: nowait postinstall skipifsilent
Filename: "{app}\legacy-mod-manager.exe"; Flags: nowait; Check: WizardSilent

[Code]
const WebView2Key = 'SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}';

function NeedsWebView2: Boolean;
begin
  Result := not (RegKeyExists(HKLM32, WebView2Key) or RegKeyExists(HKLM64, WebView2Key) or RegKeyExists(HKCU, WebView2Key));
end;
