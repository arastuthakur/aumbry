import { useEffect, useState } from 'react'
import { invoke, isTauri } from '@tauri-apps/api/core'

type Note = { id: string; title: string; body: string; updated_at: string }

export function VaultGate({ children }: { children: (logout: () => void, demo: boolean) => React.ReactNode }) {
  const [legacy, setLegacy] = useState(false)
  const [path, setPath] = useState('')
  const [create, setCreate] = useState(false)
  const [unlocked, setUnlocked] = useState(false)
  const [demo, setDemo] = useState(false)
  const [password, setPassword] = useState('')
  const [confirmation, setConfirmation] = useState('')
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  useEffect(() => { if (!isTauri()) { setError('Open the Windows desktop app to use the local vault.'); return } invoke<boolean>('legacy_vault_exists').then(setLegacy).catch(e => setError(String(e))) }, [])
  async function choose(creating: boolean) {
    setError(''); setBusy(true)
    try { const selected = await invoke<string | null>('choose_vault', { create: creating }); if (selected) { setPath(selected); setCreate(creating); setPassword(''); setConfirmation('') } } catch (err) { setError(String(err)) } finally { setBusy(false) }
  }
  async function chooseLegacy() {
    setError('')
    try { const selected = await invoke<string>('select_legacy_vault'); setPath(selected); setCreate(false); setPassword(''); setConfirmation('') } catch (err) { setError(String(err)) }
  }
  async function unlock(e: React.FormEvent) {
    e.preventDefault(); setError('')
    if (create && password !== confirmation) { setError('Passwords do not match.'); return }
    setBusy(true)
    try { await invoke('unlock_vault', { password, create }); setPassword(''); setConfirmation(''); setCreate(false); setUnlocked(true) } catch (err) { setError(String(err)) } finally { setBusy(false) }
  }
  async function startDemo() { setBusy(true); setError(''); setPassword(''); setConfirmation(''); try { await invoke('start_demo'); setDemo(true); setUnlocked(true) } catch (err) { setError(String(err)) } finally { setBusy(false) } }
  async function logout() { if (!window.confirm(demo ? 'Leave the demo? Demo changes will be discarded.' : 'Lock your vault? Any unsaved note changes will be lost.')) return; try { await invoke('lock_vault'); setUnlocked(false); setDemo(false) } catch (err) { setError(String(err)) } }
  if (unlocked) return <>{children(logout, demo)}{error && <div role="alert">{error}</div>}</>
  return <div className="vault-screen"><div className="vault-story"><div className="vault-wordmark"><span className="brand-mark">n.</span> nook<span>.</span></div><div><span className="welcome-kicker">YOUR LIFE, IN ONE PLACE</span><h2>A little space<br/>to think <em>clearly.</em></h2><p>Your notes in an encrypted file you can carry with you.</p></div><div className="vault-story-foot">✳ &nbsp; YOUR MONEY &nbsp; / &nbsp; YOUR NOTES &nbsp; / &nbsp; YOUR SPACE</div></div><form className="vault-card" onSubmit={unlock}><span className="vault-card-icon">✳</span><p className="section-kicker">WELCOME TO NOOK</p><h1>{path ? (create ? 'Create your vault.' : 'Unlock your vault.') : 'Your space, anywhere.'}</h1><p>Explore the demo first, or choose a private vault file to save your work.</p><button type="button" className="add-button" disabled={busy || !isTauri()} onClick={startDemo}>Explore the demo →</button><p>The demo is temporary and does not access your vault.</p><div className="vault-file-actions"><button type="button" className="cancel" onClick={() => choose(false)} disabled={busy}>Open a vault</button><button type="button" className="cancel" onClick={() => choose(true)} disabled={busy}>Create a vault</button></div>{legacy && <button type="button" className="legacy-link" onClick={chooseLegacy}>Open my previous local vault</button>}{path && <><div className="vault-path" title={path}>{path}</div><label>Password<input type="password" required minLength={12} autoComplete={create ? 'new-password' : 'current-password'} value={password} onChange={e => setPassword(e.target.value)}/></label>{create && <><label>Confirm password<input type="password" required minLength={12} autoComplete="new-password" value={confirmation} onChange={e => setConfirmation(e.target.value)}/></label><p>Use a long, unique passphrase. There is no online password recovery.</p></>}<button className="add-button" disabled={busy}>{busy ? 'Unlocking…' : create ? 'Create my vault →' : 'Unlock my vault →'}</button></>}{error && <p className="vault-error" role="alert">{error}</p>}<div className="vault-foot">✦ &nbsp; LOCK NOOK BEFORE COPYING YOUR VAULT FILE</div></form></div>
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
