import { useEffect, useMemo, useRef, useState } from 'react'
import { isTauri } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { BarChart3, Bell, ChevronDown, ChevronRight, CircleDollarSign, CreditCard, FileText, Goal, Landmark, LayoutDashboard, Menu, Plus, ReceiptText, RefreshCw, Search, Settings, WalletCards, X } from 'lucide-react'
import { Bar, BarChart, Cell, ResponsiveContainer, Tooltip, XAxis, YAxis } from 'recharts'
import { Account, formatInr, seededAccounts, seedTransactions, Transaction } from './types'
import { Notes } from './vault'

const nav = [
  ['Dashboard', LayoutDashboard], ['Notes', FileText], ['Transactions', ReceiptText], ['Bank Accounts', Landmark], ['Credit Cards', CreditCard], ['Credit Lines', CircleDollarSign], ['Loans & EMIs', WalletCards], ['Budgets', BarChart3], ['Savings Goals', Goal], ['Recurring Payments', RefreshCw], ['Reports', FileText]
] as const

const spending = [{ name: 'Housing', value: 28000, fill: '#4f46e5' }, { name: 'Groceries', value: 12400, fill: '#10b981' }, { name: 'Transport', value: 6800, fill: '#f59e0b' }, { name: 'Bills', value: 5100, fill: '#ec4899' }, { name: 'Other', value: 3700, fill: '#64748b' }]

function App({ onLogout }: { onLogout: () => void }) {
  const [active, setActive] = useState('Dashboard')
  const [notesDirty, setNotesDirty] = useState(false)
  const notesDirtyRef = useRef(false)
  notesDirtyRef.current = notesDirty
  useEffect(() => {
    if (!isTauri()) return
    let cleanup: (() => void) | undefined
    let disposed = false
    getCurrentWindow().onCloseRequested(event => {
      if (notesDirtyRef.current && !window.confirm('Discard unsaved note changes and close Nook?')) event.preventDefault()
    }).then(unlisten => { if (disposed) unlisten(); else cleanup = unlisten }).catch(error => console.error('Could not register window close guard:', error))
    return () => { disposed = true; cleanup?.() }
  }, [])
  const [transactions, setTransactions] = useState(seedTransactions)
  const [showAdd, setShowAdd] = useState(false)
  const [sidebar, setSidebar] = useState(true)

  const totals = useMemo(() => transactions.reduce((a, t) => {
    if (t.status !== 'reversed') a[t.direction] += t.amount
    return a
  }, { income: 0, expense: 0 }), [transactions])

  const addTransaction = (transaction: Transaction) => {
    setTransactions(current => [transaction, ...current])
    setShowAdd(false)
  }
  const navigate = (destination: string) => {
    if (active === 'Notes' && destination !== 'Notes' && notesDirty && !window.confirm('Discard unsaved note changes?')) return
    if (destination !== 'Notes') setNotesDirty(false)
    setActive(destination)
  }

  return <main className="app-shell">
    <aside className={`sidebar ${sidebar ? '' : 'collapsed'}`}>
      <div className="brand"><div className="brand-mark">n.</div>{sidebar && <span>nook<span className="brand-period">.</span><small>YOUR PERSONAL SPACE</small></span>}<button className="icon-button sidebar-toggle" onClick={() => setSidebar(!sidebar)} aria-label="Toggle navigation"><Menu size={18}/></button></div>
      <div className="workspace-label">{sidebar && 'YOUR SPACE'}</div>
      <nav>{nav.map(([label, Icon]) => <button key={label} onClick={() => navigate(label)} className={active === label ? 'active' : ''} title={label}><Icon size={19}/>{sidebar && <span>{label}</span>}</button>)}</nav>
      <div className="sidebar-bottom"><button onClick={() => navigate('Settings')} className={active === 'Settings' ? 'active' : ''}><Settings size={19}/>{sidebar && <span>Settings</span>}</button><button onClick={onLogout}>🔒 {sidebar && <span>Lock vault</span>}</button><div className="privacy-note">{sidebar && <><span className="privacy-dot"/> Local & private</>}</div></div>
    </aside>
    <section className="main-area">
      <div className="demo-notice" role="status">Finance preview: figures are sample data and transactions are not saved. Notes are saved in your encrypted vault.</div>
      <header><div><p className="eyebrow">YOUR SPACE, YOUR PACE</p><h1>{active === 'Dashboard' ? 'Your overview' : active}</h1></div><div className="header-actions"><span className="header-local"><span className="privacy-dot"/> PRIVATE BY DESIGN</span><button className="add-button" onClick={() => setShowAdd(true)}><Plus size={19}/> Add transaction</button></div></header>
      {active === 'Notes' ? <Notes onDirtyChange={setNotesDirty} /> : active === 'Dashboard' ? <Dashboard totals={totals} transactions={transactions} /> : <ModulePage active={active} accounts={seededAccounts} transactions={transactions} onAdd={() => setShowAdd(true)} />}
    </section>
    {showAdd && <TransactionDialog accounts={seededAccounts} onClose={() => setShowAdd(false)} onSave={addTransaction}/>} 
  </main>
}

function Dashboard({ totals, transactions }: { totals: { income: number; expense: number }; transactions: Transaction[] }) {
  const savings = totals.income - totals.expense
  const creditOutstanding = seededAccounts.filter(a => a.kind === 'Credit card').reduce((sum, a) => sum + Math.abs(a.balance), 0)
  const creditLimit = seededAccounts.filter(a => a.kind === 'Credit card').reduce((sum, a) => sum + (a.limit ?? 0), 0)
  return <div className="page-content dashboard">
    <section className="welcome-banner"><div><span className="welcome-kicker">A LITTLE CLARITY, EVERY DAY</span><h2>Make room for<br/><em>what matters.</em></h2><p>Your money, your thoughts, your corner of the world.</p><span className="welcome-badge">✦ &nbsp; A space that's all yours</span></div><div className="welcome-art" aria-hidden="true"><div className="art-orbit orbit-one"/><div className="art-orbit orbit-two"/><div className="art-disc">✳</div><span className="art-spark one">✦</span><span className="art-spark two">✳</span><span className="art-caption">GOOD THINGS<br/>GROW HERE</span></div></section>
    <section className="period-row"><div><p className="section-kicker">THE BIG PICTURE</p><h2>Your money at a glance</h2><p>Sample financial overview · January 2027</p></div><span className="period-select">January 2027 <ChevronDown size={16}/></span></section>
    <section className="metric-grid">
      <Metric label="Total income" value={formatInr(totals.income)} change="↑ 12.4% vs last month" tone="green" icon="↗"/>
      <Metric label="Total spent" value={formatInr(totals.expense)} change="↓ 8.2% vs last month" tone="orange" icon="↘"/>
      <Metric label="Net savings" value={formatInr(savings)} change={`${totals.income ? Math.round(savings / totals.income * 100) : 0}% savings rate`} tone="indigo" icon="◎"/>
      <Metric label="Net worth" value={formatInr(94302000)} change="↑ 4.1% this year" tone="blue" icon="◇"/>
    </section>
    <section className="dashboard-grid">
      <article className="panel spending-panel"><div className="panel-heading"><div><h3>Spending by category</h3><p>January 2027</p></div><button className="text-button">View report <ChevronRight size={16}/></button></div><div className="chart-wrap"><ResponsiveContainer width="100%" height={245}><BarChart data={spending} barSize={28}><XAxis dataKey="name" axisLine={false} tickLine={false} tick={{fill:'#64748b',fontSize:12}}/><YAxis axisLine={false} tickLine={false} tick={{fill:'#94a3b8',fontSize:11}} tickFormatter={v => `₹${v / 1000}k`}/><Tooltip formatter={(value: number) => [`₹${value.toLocaleString('en-IN')}`, 'Spent']} cursor={{fill:'#f8fafc'}}/><Bar dataKey="value" radius={[6,6,0,0]}>{spending.map(e => <Cell key={e.name} fill={e.fill}/>)}</Bar></BarChart></ResponsiveContainer></div></article>
      <article className="panel cash-panel"><div className="panel-heading"><div><h3>Cash position</h3><p>Across your bank accounts</p></div><Landmark size={20} className="panel-icon"/></div>{seededAccounts.filter(a => a.kind === 'Bank').map(account => <div className="balance-row" key={account.id}><span className="account-dot" style={{background: account.color}}/><span className="grow">{account.name}</span><strong>{formatInr(account.balance)}</strong></div>)}<div className="total-row"><span>Total available</span><strong>{formatInr(seededAccounts.filter(a => a.kind === 'Bank').reduce((s,a) => s+a.balance, 0))}</strong></div></article>
      <article className="panel activity-panel"><div className="panel-heading"><div><h3>Recent activity</h3><p>Your latest transactions</p></div><button className="text-button">All transactions <ChevronRight size={16}/></button></div><div className="activity-list">{transactions.slice(0, 4).map(t => <div className="activity" key={t.id}><div className={`activity-icon ${t.direction}`}>{t.direction === 'income' ? '↓' : '↑'}</div><div className="grow"><strong>{t.description}</strong><p>{t.category} · {t.accountName}</p></div><div className="activity-amount"><strong className={t.direction}>{t.direction === 'income' ? '+' : '−'}{formatInr(t.amount)}</strong><p>{new Date(`${t.transactionDate}T12:00:00`).toLocaleDateString('en-IN',{day:'numeric',month:'short'})}</p></div></div>)}</div></article>
      <article className="panel credit-panel"><div className="panel-heading"><div><h3>Credit at a glance</h3><p>Keep utilization healthy</p></div><CreditCard size={20} className="panel-icon"/></div><div className="credit-number"><strong>{formatInr(creditOutstanding)}</strong><span>outstanding</span></div><div className="utilization"><div><span>Utilization</span><strong>{Math.round(creditOutstanding / creditLimit * 100)}%</strong></div><div className="progress"><i style={{width: `${creditOutstanding / creditLimit * 100}%`}}/></div><small>{formatInr(creditLimit - creditOutstanding)} available across credit facilities</small></div><div className="reminder"><span>◷</span><div><strong>Example reminder</strong><p>Sample upcoming payment</p></div></div></article>
    </section>
  </div>
}

function Metric({ label, value, change, tone, icon }: {label:string; value:string; change:string; tone:string; icon:string}) { return <article className="metric"><div className={`metric-icon ${tone}`}>{icon}</div><p>{label}</p><h2>{value}</h2><small className={tone}>{change}</small></article> }

function ModulePage({ active, accounts, transactions, onAdd }: { active: string; accounts: Account[]; transactions: Transaction[]; onAdd: () => void }) {
  const descriptions: Record<string, string> = { Transactions:'Search, review and keep every movement of money accurate.', 'Bank Accounts':'Balances and reconciliation for your cash accounts.', 'Credit Cards':'Card balances, issuer-level shared limits and due dates.', 'Credit Lines':'Track drawdowns, repayments and daily interest.', 'Loans & EMIs':'Separate principal and interest for a true financial picture.', Budgets:'Plan category spending before the month runs away.', 'Savings Goals':'Turn goals into a steady contribution plan.', 'Recurring Payments':'Review scheduled payments before they post.', Reports:'Private reports, ready to export.', Settings:'Control security, data and preferences.' }
  return <div className="page-content module-page"><section className="module-title"><div><p className="eyebrow">ARTHADESK</p><h2>{active}</h2><p>{descriptions[active]}</p></div><button className="add-button" onClick={onAdd}><Plus size={18}/> Add transaction</button></section><article className="panel table-panel"><div className="table-tools"><strong>{active === 'Transactions' ? 'All transactions' : 'Your financial records'}</strong><div className="fake-search"><Search size={16}/> Search records</div></div><div className="record-list">{(active === 'Transactions' ? transactions : accounts).map((item: Transaction | Account) => 'transactionDate' in item ? <div className="record" key={item.id}><span className={`status-dot ${item.status}`}/><div className="grow"><strong>{item.description}</strong><p>{item.category} · {item.paymentMethod}</p></div><span>{item.accountName}</span><strong className={item.direction}>{item.direction === 'income' ? '+' : '−'}{formatInr(item.amount)}</strong></div> : <div className="record" key={item.id}><span className="account-dot" style={{background:item.color}}/><div className="grow"><strong>{item.name}</strong><p>{item.kind}{item.limit ? ` · Limit ${formatInr(item.limit)}` : ''}</p></div><strong>{formatInr(item.balance)}</strong></div>)}</div></article></div>
}

function TransactionDialog({ accounts, onClose, onSave }: { accounts: Account[]; onClose: () => void; onSave: (t: Transaction) => void }) {
  const [direction, setDirection] = useState<'expense'|'income'>('expense')
  const [amount, setAmount] = useState('')
  const [description, setDescription] = useState('')
  const [account, setAccount] = useState(accounts[0].name)
  const valid = Number(amount) > 0 && description.trim()
  const save = () => { if (!valid) return; onSave({id: crypto.randomUUID(), transactionDate: new Date().toISOString().slice(0,10), description: description.trim(), amount: Math.round(Number(amount) * 100), direction, category: direction === 'income' ? 'Other income' : 'Uncategorized', accountName: account, paymentMethod: 'UPI', status: 'cleared'}) }
  return <div className="modal-backdrop" role="presentation" onMouseDown={onClose}><section className="transaction-modal" role="dialog" aria-modal="true" aria-label="Add transaction" onMouseDown={e => e.stopPropagation()}><div className="modal-header"><div><p className="eyebrow">NEW RECORD</p><h2>Add transaction</h2></div><button className="icon-button" onClick={onClose}><X size={19}/></button></div><div className="type-picker"><button className={direction === 'expense' ? 'selected expense' : ''} onClick={() => setDirection('expense')}>Expense</button><button className={direction === 'income' ? 'selected income' : ''} onClick={() => setDirection('income')}>Income</button></div><label>Amount <div className="amount-field"><span>₹</span><input autoFocus inputMode="decimal" value={amount} onChange={e=>setAmount(e.target.value)} placeholder="0" /></div></label><label>Description<input value={description} onChange={e=>setDescription(e.target.value)} placeholder="What was this for?" /></label><label>Account<select value={account} onChange={e=>setAccount(e.target.value)}>{accounts.map(a=><option key={a.id}>{a.name}</option>)}</select></label><div className="modal-actions"><button className="cancel" onClick={onClose}>Cancel</button><button className="add-button" disabled={!valid} onClick={save}>Save transaction</button></div></section></div>
}

export default App
