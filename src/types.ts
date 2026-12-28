export type Money = number // integer paise only; never a floating point currency value

export type Transaction = {
  id: string
  transactionDate: string
  description: string
  amount: Money
  direction: 'income' | 'expense'
  category: string
  accountName: string
  paymentMethod: string
  status: 'cleared' | 'pending' | 'reversed'
}

export type Account = { id: string; name: string; kind: 'Bank' | 'Credit card' | 'Credit line'; balance: Money; limit?: Money; color: string }

export const formatInr = (paise: Money, compact = false) => new Intl.NumberFormat('en-IN', {
  style: 'currency', currency: 'INR', minimumFractionDigits: paise % 100 ? 2 : 0, maximumFractionDigits: 2,
  notation: compact ? 'compact' : 'standard', compactDisplay: 'short'
}).format(paise / 100)

export const seededAccounts: Account[] = [
  { id: 'checking', name: 'Everyday account', kind: 'Bank', balance: 12000000, color: '#4f46e5' },
  { id: 'savings', name: 'Savings account', kind: 'Bank', balance: 5000000, color: '#059669' },
  { id: 'bills', name: 'Bills account', kind: 'Bank', balance: 2500000, color: '#f97316' },
  { id: 'card-group', name: 'Example cards · shared limit', kind: 'Credit card', balance: -2500000, limit: 20000000, color: '#dc2626' },
  { id: 'card', name: 'Example credit card', kind: 'Credit card', balance: -500000, limit: 10000000, color: '#7c3aed' },
  { id: 'credit-line', name: 'Example credit line', kind: 'Credit line', balance: -1000000, limit: 5000000, color: '#0f766e' }
]

export const seedTransactions: Transaction[] = [
  { id: 't1', transactionDate: '2027-01-28', description: 'Monthly salary', amount: 10000000, direction: 'income', category: 'Salary', accountName: 'Everyday account', paymentMethod: 'Net Banking', status: 'cleared' },
  { id: 't2', transactionDate: '2027-01-27', description: 'Groceries', amount: 350000, direction: 'expense', category: 'Groceries', accountName: 'Example credit card', paymentMethod: 'Credit Card', status: 'cleared' },
  { id: 't3', transactionDate: '2027-01-25', description: 'Home rent', amount: 2000000, direction: 'expense', category: 'Housing', accountName: 'Everyday account', paymentMethod: 'UPI', status: 'cleared' },
  { id: 't4', transactionDate: '2027-01-24', description: 'Transport', amount: 200000, direction: 'expense', category: 'Transport', accountName: 'Example credit card', paymentMethod: 'Credit Card', status: 'cleared' },
  { id: 't5', transactionDate: '2027-01-22', description: 'Freelance project', amount: 1000000, direction: 'income', category: 'Freelance', accountName: 'Savings account', paymentMethod: 'NEFT / IMPS', status: 'cleared' }
]
