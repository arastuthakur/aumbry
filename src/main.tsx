import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import './styles.css'
import App from './App'
import { VaultGate } from './vault'

createRoot(document.getElementById('root')!).render(<StrictMode><VaultGate>{logout => <App onLogout={logout}/>}</VaultGate></StrictMode>)
