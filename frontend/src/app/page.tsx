'use client';
import Head from 'next/head';
export default function Home() {
  return (
    <>
      <Head><title>devdocs</title></Head>
      <main className="min-h-screen bg-gray-950 text-white flex items-center justify-center">
        <div className="text-center">
          <h1 className="text-5xl font-bold mb-4">devdocs</h1>
          <p className="text-gray-400">Every dev doc in one place</p>
        </div>
      </main>
    </>
  );
}
