'use client'
import { useState, useEffect } from 'react'
export default function Home() {
  const [query, setQuery] = useState('')
  const [docs, setDocs] = useState<any[]>([])
  const [selected, setSelected] = useState<any>(null)
  const search = async () => {
    const res = await fetch(`/api/docs?q=${encodeURIComponent(query)}`)
    const data = await res.json()
    setDocs(data)
  }
  useEffect(() => { search() }, [])
  const open = async (slug: string) => {
    const res = await fetch(`/api/docs/${slug}`)
    const data = await res.json()
    setSelected(data)
  }
  return (
    <main className="min-h-screen p-8">
      <div className="max-w-4xl mx-auto">
        <h1 className="text-5xl font-bold mb-2 bg-gradient-to-r from-teal-400 to-cyan-600 bg-clip-text text-transparent">DevDocs</h1>
        <p className="text-gray-400 mb-8">Every dev doc in one place</p>
        <input value={query} onChange={e => { setQuery(e.target.value); search() }} placeholder="Search documentation..." className="w-full p-3 rounded-lg bg-white/10 border border-white/20 text-white placeholder-gray-500 focus:outline-none focus:border-teal-500 mb-8" />
        {selected ? (
          <div>
            <button onClick={() => setSelected(null)} className="mb-4 text-teal-400 hover:text-teal-300">← Back</button>
            <h2 className="text-2xl font-bold mb-2">{selected.name} <span className="text-gray-400 text-sm">v{selected.version}</span></h2>
            <div className="bg-white/10 backdrop-blur-sm rounded-xl p-6 border border-white/20 whitespace-pre-wrap font-mono text-sm">{selected.content}</div>
          </div>
        ) : (
          <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
            {docs.map((doc: any) => (
              <div key={doc.slug} onClick={() => open(doc.slug)} className="bg-white/10 backdrop-blur-sm rounded-xl p-4 border border-white/20 cursor-pointer hover:scale-105 transition">
                <h3 className="font-semibold">{doc.name}</h3>
                <p className="text-sm text-gray-400">v{doc.version}</p>
                <span className="text-xs px-2 py-1 bg-teal-500/20 text-teal-300 rounded-full">{doc.category}</span>
              </div>
            ))}
          </div>
        )}
      </div>
    </main>
  )
}
