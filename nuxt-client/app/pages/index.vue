<template>
  <main class="container">
    <h1>🚀 Did I Moon Dashboard</h1>
    <p class="subtitle">Fun live-style snapshots: leaderboard, biggest moons, and latest moons.</p>

    <div class="grid">
      <section class="card">
        <h2>🏆 Leaderboard</h2>
        <ul>
          <li v-for="entry in dashboard?.leaderboard ?? []" :key="`leader-${entry.symbol}`">
            <strong>{{ entry.coin }} ({{ entry.symbol }})</strong>
            <span>{{ formatPercent(entry.gain_percent) }}</span>
          </li>
        </ul>
      </section>

      <section class="card">
        <h2>🌕 Biggest Moons</h2>
        <ul>
          <li v-for="entry in dashboard?.biggest_moons ?? []" :key="`big-${entry.symbol}`">
            <strong>{{ entry.coin }} ({{ entry.symbol }})</strong>
            <span>{{ formatMoney(entry.value_usd - entry.invested_usd) }}</span>
          </li>
        </ul>
      </section>

      <section class="card">
        <h2>🕒 Last Moons</h2>
        <ul>
          <li v-for="entry in dashboard?.last_moons ?? []" :key="`last-${entry.symbol}`">
            <strong>{{ entry.coin }} ({{ entry.symbol }})</strong>
            <span>{{ formatDate(entry.timestamp) }}</span>
          </li>
        </ul>
      </section>
    </div>
  </main>
</template>

<script setup lang="ts">
const dashboard = await useMoonApi()

const formatMoney = (value: number) =>
  new Intl.NumberFormat('en-US', { style: 'currency', currency: 'USD' }).format(value)

const formatPercent = (value: number) => `${value.toFixed(2)}%`

const formatDate = (value: string) =>
  new Intl.DateTimeFormat('en-US', {
    month: 'short',
    day: '2-digit',
    hour: '2-digit',
    minute: '2-digit'
  }).format(new Date(value))
</script>

<style scoped>
.container {
  max-width: 1100px;
  margin: 0 auto;
  padding: 2rem 1rem 3rem;
}

h1 {
  font-size: 2rem;
  margin-bottom: 0.5rem;
}

.subtitle {
  color: #cbd5e1;
  margin-bottom: 1.5rem;
}

.grid {
  display: grid;
  gap: 1rem;
  grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
}

.card {
  border: 1px solid #334155;
  border-radius: 12px;
  background: #111827;
  padding: 1rem;
}

.card h2 {
  margin: 0 0 0.75rem;
}

ul {
  list-style: none;
  margin: 0;
  padding: 0;
}

li {
  display: flex;
  justify-content: space-between;
  padding: 0.45rem 0;
  border-bottom: 1px solid #1f2937;
  gap: 0.5rem;
}

li:last-child {
  border-bottom: 0;
}
</style>
