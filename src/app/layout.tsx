import './globals.css'
export const metadata = { title: 'DevDocs - Every dev doc in one place', description: 'Every dev doc in one place' }
export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (<html lang="en"><body className="antialiased">{children}</body></html>)
}
