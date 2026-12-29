import { useEffect, useState } from 'react'
import { invoke, isTauri } from '@tauri-apps/api/core'
import { ArrowRight, FolderOpen, KeyRound, LockKeyhole, Plus } from 'lucide-react'
import { ZenvelliaMark } from './BrandMark'

type Note = { id: string; title: string; body: string; updated_at: string }

export function VaultGate({ children }: { children: (logout: () => void, demo: boolean) => React.ReactNode }) {
  const [legacy, setLegacy] = useState(false)
  const [mobile, setMobile] = useState(false)
  const [path, setPath] = useState('')
  const [restoring, setRestoring] = useState(false)
  const [create, setCreate] = useState(false)
  const [unlocked, setUnlocked] = useState(false)
  const [demo, setDemo] = useState(false)
  const [password, setPassword] = useState('')
  const [confirmation, setConfirmation] = useState('')
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  useEffect(() => {
    if (unlocked) return
    if (!isTauri()) { setError('Open the Zenvellia app to use the local vault.'); return }
    invoke<boolean>('is_mobile').then(setMobile).catch(() => {})
    invoke<boolean>('legacy_vault_exists').then(setLegacy).catch(e => setError(String(e)))
  }, [unlocked])
  async function choose(creating: boolean) {
    setError(''); setBusy(true)
    try { const selected = await invoke<string | null>('choose_vault', { create: creating }); if (selected) { setPath(selected); setCreate(creating); setRestoring(false); setPassword(''); setConfirmation('') } } catch (err) { setError(String(err)) } finally { setBusy(false) }
  }
  async function chooseLegacy() {
    setError(''); setBusy(true)
    try { const selected = await invoke<string>('select_legacy_vault'); setPath(selected); setCreate(false); setRestoring(mobile); setPassword(''); setConfirmation('') } catch (err) { setError(String(err)) } finally { setBusy(false) }
  }
  async function importBackup() {
    setError(''); setBusy(true)
    try {
      if (await invoke<boolean>('import_vault')) {
        setPath('Selected vault file')
        setCreate(false)
        setRestoring(true)
        setPassword('')
        setConfirmation('')
      }
    } catch (err) { setError(String(err)) } finally { setBusy(false) }
  }
  async function unlock(e: React.FormEvent) {
    e.preventDefault(); setError('')
    if (create && password !== confirmation) { setError('Passwords do not match.'); return }
    setBusy(true)
    try { await invoke('unlock_vault', { password, create }); setPassword(''); setConfirmation(''); setPath(''); setCreate(false); setRestoring(false); setUnlocked(true) } catch (err) { setError(String(err)) } finally { setBusy(false) }
  }
  async function startDemo() { setBusy(true); setError(''); setPassword(''); setConfirmation(''); try { await invoke('start_demo'); setDemo(true); setUnlocked(true) } catch (err) { setError(String(err)) } finally { setBusy(false) } }
  async function logout() { if (!window.confirm(demo ? 'Leave the demo? Demo changes will be discarded.' : 'Lock your vault? Any unsaved note changes will be lost.')) return; try { await invoke('lock_vault'); setUnlocked(false); setDemo(false) } catch (err) { setError(String(err)) } }
  if (unlocked) return <>{children(logout, demo)}{error && <div role="alert">{error}</div>}</>
  return (
    <div className="vault-screen">
      <div className="vault-story">
        <div className="vault-wordmark">
          <ZenvelliaMark size={38} dark={false} />
          <span className="wordmark-text">zenvellia<span className="brand-period">.</span></span>
        </div>
        <div className="vault-story-copy">
          <span className="welcome-kicker">YOUR LIFE, IN ONE PLACE</span>
          <h2>A quiet alcove<br />to think <em>clearly.</em></h2>
          <p>{mobile ? 'Your notes and entries encrypted right on this device.' : 'Your notes and everyday ledger in one encrypted file you own.'}</p>
        </div>
        <div className="vault-story-foot">YOUR MONEY &nbsp; / &nbsp; YOUR NOTES &nbsp; / &nbsp; YOUR SPACE</div>
      </div>

      <form className="vault-card" onSubmit={unlock}>
        <div className="vault-card-badge">
          <ZenvelliaMark size={44} dark />
        </div>
        <p className="section-kicker">WELCOME TO ZENVELLIA</p>
        <h1>{path ? (restoring ? 'Restore your vault.' : create ? 'Create your vault.' : 'Unlock your vault.') : 'Your space, anywhere.'}</h1>
        <p className="vault-subtitle">{mobile ? 'Try the temporary demo first, or unlock your encrypted on-device vault.' : 'Try the temporary demo first, or choose a private vault file to save your work.'}</p>

        <button type="button" className="add-button vault-primary-btn" disabled={busy || !isTauri()} onClick={startDemo}>
          <span>Explore the demo</span>
          <ArrowRight size={16} />
        </button>
        <p className="vault-helper">Demo data is temporary and never touches your vault.</p>

        <div className="vault-divider"><span>OR USE A PRIVATE VAULT</span></div>

        <div className="vault-file-actions">
          <button type="button" className="cancel vault-action-btn" onClick={() => choose(false)} disabled={busy}>
            <FolderOpen size={16} />
            <span>{mobile ? 'Open my vault' : 'Open a vault'}</span>
          </button>
          <button type="button" className="cancel vault-action-btn" onClick={() => choose(true)} disabled={busy}>
            <Plus size={16} />
            <span>{mobile ? 'Create my vault' : 'Create a vault'}</span>
          </button>
        </div>

        {mobile && (
          <button type="button" className="legacy-link" disabled={busy} onClick={importBackup}>
            <FolderOpen size={14} />
            <span>Restore from an encrypted file</span>
          </button>
        )}
        {legacy && (
          <button type="button" className="legacy-link" disabled={busy} onClick={chooseLegacy}>
            <KeyRound size={14} />
            <span>Open my previous local vault</span>
          </button>
        )}

        {path && (
          <div className="vault-unlock-section">
            <div className="vault-path" title={path}>{path}</div>
            {restoring && <p className="vault-helper">This file becomes your active vault. If a vault already exists on this device, it is kept as a previous local vault.</p>}
            <label>
              Password
              <input type="password" required minLength={12} autoComplete={create ? 'new-password' : 'current-password'} value={password} onChange={e => setPassword(e.target.value)} />
            </label>
            {create && (
              <>
                <label>
                  Confirm password
                  <input type="password" required minLength={12} autoComplete="new-password" value={confirmation} onChange={e => setConfirmation(e.target.value)} />
                </label>
                <p className="vault-helper">Use a long, unique passphrase. There is no online password recovery.</p>
              </>
            )}
            <button className="add-button vault-primary-btn" disabled={busy}>
              <span>{busy ? 'Working…' : restoring ? 'Restore and unlock' : create ? 'Create my vault' : 'Unlock my vault'}</span>
              <ArrowRight size={16} />
            </button>
          </div>
        )}

        {error && <p className="vault-error" role="alert">{error}</p>}
        <div className="vault-foot">
          <LockKeyhole size={12} />
          <span>{mobile ? 'ENCRYPTED LOCAL VAULT ON THIS DEVICE' : 'LOCK ZENVELLIA BEFORE COPYING YOUR VAULT FILE'}</span>
        </div>
      </form>
    </div>
  )
}

export function Notes({ onDirtyChange }: { onDirtyChange: (dirty: boolean) => void }) {
  const [notes, setNotes] = useState<Note[]>([]); const [id, setId] = useState(''); const [title, setTitle] = useState(''); const [body, setBody] = useState(''); const [query, setQuery] = useState(''); const [error, setError] = useState(''); const [dirty, setDirty] = useState(false)
  const [saving, setSaving] = useState(false)
  function markDirty(value: boolean) { setDirty(value); onDirtyChange(value) }
  async function refresh() { setNotes(await invoke<Note[]>('list_notes')) }
  useEffect(() => { refresh().catch(e => setError(String(e))) }, [])
  function choose(note?: Note) { if (saving || (dirty && !window.confirm('Discard unsaved changes?'))) return; setId(note?.id ?? ''); setTitle(note?.title ?? ''); setBody(note?.body ?? ''); markDirty(false) }
  async function save() { if (saving) return; setSaving(true); try { const noteId = id || crypto.randomUUID(); await invoke('save_note', { id: noteId, title, body }); setId(noteId); markDirty(false); setError(''); await refresh() } catch(e) { setError(String(e)) } finally { setSaving(false) } }
  async function remove() { if (saving || !id || !window.confirm('Delete this note permanently?')) return; setSaving(true); try { await invoke('delete_note', { id }); setId(''); setTitle(''); setBody(''); markDirty(false); await refresh() } catch(e) { setError(String(e)) } finally { setSaving(false) } }
  return <div className="page-content"><section className="module-title"><div><h2>Personal notes</h2><p>Capture ideas and search your private notes.</p></div><button className="add-button" disabled={saving} onClick={() => choose()}>+ New note</button></section><div className="notes-layout"><aside className="panel"><input aria-label="Search notes" placeholder="Search notes" value={query} onChange={e => setQuery(e.target.value)}/>{notes.filter(n => `${n.title} ${n.body}`.toLowerCase().includes(query.toLowerCase())).map(n => <button className="note-item" disabled={saving} key={n.id} onClick={() => choose(n)}>{n.title}</button>)}</aside><div className="panel note-editor"><label>Title<input disabled={saving} value={title} onChange={e => {setTitle(e.target.value); markDirty(true)}} placeholder="Note title"/></label><label>Note<textarea disabled={saving} value={body} onChange={e => {setBody(e.target.value); markDirty(true)}} placeholder="Write anything…"/></label>{error && <p className="vault-error" role="alert">{error}</p>}<div className="modal-actions">{id && <button className="cancel" disabled={saving} onClick={remove}>Delete</button>}<button className="add-button" disabled={saving || !title.trim()} onClick={save}>{saving ? 'Saving…' : 'Save note'}</button></div></div></div></div>
}
