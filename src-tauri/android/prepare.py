"""Apply the vault bridge and private storage settings to a generated Android project."""

from pathlib import Path


source = Path(__file__).resolve().parent
main = source.parent / "gen" / "android" / "app" / "src" / "main"
plugin = main / "java" / "app" / "zenvellia" / "bridge"
plugin.mkdir(parents=True, exist_ok=True)
(plugin / "VaultFiles.kt").write_bytes((source / "VaultFiles.kt").read_bytes())
(main.parents[1] / "zenvellia-bridge.pro").write_text(
    "-keep class app.zenvellia.bridge.** { *; }\n",
    encoding="utf-8",
)

manifest = main / "AndroidManifest.xml"
text = manifest.read_text(encoding="utf-8")
backup_attributes = (
    'android:allowBackup="false"\n'
    '        android:fullBackupContent="false"\n'
    '        android:dataExtractionRules="@xml/vault_backup_rules"'
)
if 'android:allowBackup="false"' not in text:
    if text.count("<application") != 1 or "android:allowBackup" in text:
        raise SystemExit("Unexpected generated application manifest")
    text = text.replace("<application", f"<application\n        {backup_attributes}", 1)
    manifest.write_text(text, encoding="utf-8")

resources = main / "res" / "xml"
resources.mkdir(parents=True, exist_ok=True)
(resources / "vault_backup_rules.xml").write_text(
    '<data-extraction-rules>\n'
    '    <cloud-backup><exclude domain="root" path="." /><exclude domain="file" path="." /></cloud-backup>\n'
    '    <device-transfer><exclude domain="root" path="." /><exclude domain="file" path="." /></device-transfer>\n'
    '</data-extraction-rules>\n',
    encoding="utf-8",
)
