import { NextRequest, NextResponse } from 'next/server'
export async function GET(req: NextRequest, { params }: { params: { technology: string } }) {
  const res = await fetch(`http://localhost:3001/docs/${params.technology}`)
  return NextResponse.json(await res.json())
}
