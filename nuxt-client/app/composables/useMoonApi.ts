type MoonEntry = {
  coin: string
  symbol: string
  gain_percent: number
  invested_usd: number
  value_usd: number
  timestamp: string
}

type MoonDashboard = {
  leaderboard: MoonEntry[]
  biggest_moons: MoonEntry[]
  last_moons: MoonEntry[]
}

const fallbackDashboard: MoonDashboard = {
  leaderboard: [
    {
      coin: 'Bitcoin',
      symbol: 'BTC',
      gain_percent: 2320.4,
      invested_usd: 100,
      value_usd: 2420.4,
      timestamp: new Date().toISOString()
    },
    {
      coin: 'Solana',
      symbol: 'SOL',
      gain_percent: 780.2,
      invested_usd: 250,
      value_usd: 2200.5,
      timestamp: new Date().toISOString()
    },
    {
      coin: 'Dogecoin',
      symbol: 'DOGE',
      gain_percent: 520.1,
      invested_usd: 80,
      value_usd: 496.1,
      timestamp: new Date().toISOString()
    }
  ],
  biggest_moons: [],
  last_moons: []
}

fallbackDashboard.biggest_moons = [...fallbackDashboard.leaderboard]
fallbackDashboard.last_moons = [...fallbackDashboard.leaderboard].reverse()

export const useMoonApi = async () => {
  const config = useRuntimeConfig()
  const baseUrl = config.public.moonApiBase

  try {
    return await $fetch<MoonDashboard>(`${baseUrl}/api/dashboard`)
  } catch {
    return fallbackDashboard
  }
}
