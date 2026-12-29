import { useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { LockKeyhole } from 'lucide-react'

export function VaultSettings({ demo, onLogout }: { demo: boolean; onLogout: () => void }) {
  const [password, setPassword] = useState('')
  const [confirmation, setConfirmation] = useState('')
  const [busy, setBusy] = useState(false)
  const [status, setStatus] = useState('')
  const [error, setError] = useState('')

  async function save(event: React.FormEvent) {
    event.preventDefault()
    if (busy) return
    setStatus('')
    setError('')
    if (password !== confirmation) {
      setError('The backup passwords do not match.')
      return
    }
    setBusy(true)
    try {
      if (await invoke<boolean>('export_vault', { password })) {
        setPassword('')
        setConfirmation('')
        setStatus('Encrypted backup saved.')
      }
    } catch (err) {
      setError(String(err))
    } finally {
      setBusy(false)
    }
  }

  return (
    <div className="page-content">
      <article className="panel vault-settings">
        <h2>Vault and backups</h2>
        {demo ? <p>Create or open a private vault to export a backup.</p> : (
          <form onSubmit={save}>
            <p>Save an encrypted copy of your notes and transactions. To restore, reopen the file on Windows or choose Restore from an encrypted file on Android.</p>
            <p>Choose a password for this backup. You will need it to open the file.</p>
            <label>Backup password<input type="password" autoComplete="new-password" minLength={12} required value={password} onChange={e => setPassword(e.target.value)} disabled={busy} /></label>
            <label>Confirm backup password<input type="password" autoComplete="new-password" minLength={12} required value={confirmation} onChange={e => setConfirmation(e.target.value)} disabled={busy} /></label>
            <button className="add-button" disabled={busy}>{busy ? 'Preparing backup…' : 'Export encrypted backup'}</button>
            {status && <p role="status">{status}</p>}
            {error && <p className="vault-error" role="alert">{error}</p>}
          </form>
        )}
        <button className="cancel" onClick={onLogout} disabled={busy}><LockKeyhole size={16} />{demo ? 'Leave demo' : 'Lock vault'}</button>
      </article>
    </div>
  )
}
