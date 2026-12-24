; Installeur Inno Setup. Compilation : iscc /DAppVersion=0.2.1 installer\legacy-mod-manager.iss
; Option : /DExePath=<chemin de legacy-mod-manager.exe>
#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef ExePath
  #define ExePath "..\app\target\release\legacy-mod-manager.exe"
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
SetupIconFile=..\app\icons\icon.ico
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

[Icons]
Name: "{group}\Legacy Mod Manager"; Filename: "{app}\legacy-mod-manager.exe"
Name: "{autodesktop}\Legacy Mod Manager"; Filename: "{app}\legacy-mod-manager.exe"; Tasks: desktopicon

[Run]
; Lancement normal en fin d'installation, et automatique après une mise à jour silencieuse.
Filename: "{app}\legacy-mod-manager.exe"; Description: "Lancer Legacy Mod Manager"; Flags: nowait postinstall skipifsilent
Filename: "{app}\legacy-mod-manager.exe"; Flags: nowait; Check: WizardSilent
