<template>
  <div class="flex h-screen bg-surface-white text-ink-gray-9">
    <Sidebar v-model:collapsed="collapsed" class="border-r border-outline-gray-2">
      <SidebarHeader title="BenchGUI" :subtitle="benchRoot" class="px-3 py-3 border-b border-outline-gray-2" />
      <div class="flex-1 overflow-y-auto p-2 space-y-0.5">
        <SidebarItem
          v-for="l in links"
          :key="l.to"
          :label="l.label"
          :route="l.to"
          :icon="l.icon"
        />
      </div>
      <div class="p-2 border-t border-outline-gray-2">
        <button
          class="w-full flex items-center gap-2 px-3 py-2 rounded-md text-xs text-ink-gray-6 hover:bg-surface-gray-2"
          @click="showPalette = true"
        >
          <LucideSearch class="h-4 w-4" />
          <span class="flex-1 text-left">Quick actions</span>
          <kbd class="text-[10px] bg-surface-gray-2 px-1.5 py-0.5 rounded">⌘K</kbd>
        </button>
        <SidebarCollapseToggle />
      </div>
    </Sidebar>

    <div class="flex-1 flex flex-col overflow-hidden">
      <header class="sticky top-0 z-10 border-b border-outline-gray-2 bg-surface-white px-5 py-2.5">
        <div class="flex items-center justify-between h-7 gap-3">
          <slot name="header" />
          <div class="flex items-center gap-2">
            <select v-model="quickSite" class="text-xs border border-outline-gray-2 rounded px-2 py-1 bg-surface-white text-ink-gray-7">
              <option value="">Quick site…</option>
              <option v-for="s in sites" :key="s" :value="s">{{ s.replace(/^\*\s*/, '') }}</option>
            </select>
            <Button size="xs" variant="subtle" @click="goSite" :disabled="!quickSite">Go</Button>
            <Button size="xs" variant="subtle" @click="showPalette = true">
              <template #prefix><LucideSearch class="h-3.5 w-3.5" /></template>
              ⌘K
            </Button>
          </div>
        </div>
      </header>
      <main class="flex-1 overflow-auto">
        <router-view />
      </main>
    </div>

    <!-- Command palette -->
    <div v-if="showPalette" class="fixed inset-0 z-50 flex items-start justify-center pt-20 bg-black/40" @click.self="showPalette = false">
      <div class="bg-surface-white rounded-lg shadow-xl w-full max-w-lg border border-outline-gray-2">
        <div class="p-3 border-b border-outline-gray-2">
          <input
            v-model="paletteQuery"
            ref="paletteInput"
            class="w-full bg-transparent text-sm text-ink-gray-9 placeholder-ink-gray-4 outline-none"
            placeholder="Type a command or search…"
            @keydown.escape="showPalette = false"
            @keydown.enter="runPalette"
          />
        </div>
        <div class="max-h-80 overflow-y-auto p-2">
          <button
            v-for="a in filteredActions"
            :key="a.id"
            class="w-full text-left px-3 py-2 rounded-md text-sm hover:bg-surface-gray-2 flex items-center gap-3"
            @click="execAction(a)"
          >
            <component :is="a.icon" class="h-4 w-4 text-ink-gray-5" />
            <span class="flex-1">{{ a.label }}</span>
            <span class="text-xs text-ink-gray-4">{{ a.hint }}</span>
          </button>
          <div v-if="!filteredActions.length" class="px-3 py-6 text-center text-sm text-ink-gray-5">
            No matching actions
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch, onMounted, onBeforeUnmount } from 'vue'
import { useRouter } from 'vue-router'
import axios from 'axios'
import { Sidebar, SidebarHeader, SidebarItem, SidebarCollapseToggle } from 'frappe-ui'
import LucideLayoutDashboard from '~icons/lucide/layout-dashboard'
import LucideServer from '~icons/lucide/server'
import LucidePackage from '~icons/lucide/package'
import LucideRocket from '~icons/lucide/rocket'
import LucideTerminal from '~icons/lucide/terminal'
import LucideSearch from '~icons/lucide/search'
import LucideRefreshCw from '~icons/lucide/refresh-cw'
import LucideDatabase from '~icons/lucide/database'
import LucideDownload from '~icons/lucide/download'
import LucideTrash2 from '~icons/lucide/trash-2'
import LucideSettings from '~icons/lucide/settings'
import LucidePlay from '~icons/lucide/play'

const router = useRouter()
const benchRoot = ref('')
const collapsed = ref(localStorage.collapsed === 'true')
const sites = ref<string[]>([])
const quickSite = ref('')
const showPalette = ref(false)
const paletteQuery = ref('')
const paletteInput = ref<HTMLInputElement | null>(null)

const links = [
  { to: '/dashboard', label: 'Dashboard', icon: LucideLayoutDashboard },
  { to: '/sites', label: 'Sites', icon: LucideServer },
  { to: '/apps', label: 'Apps', icon: LucidePackage },
  { to: '/deployment', label: 'Deployment', icon: LucideRocket },
  { to: '/command', label: 'Command Runner', icon: LucideTerminal },
]

const actions = [
  { id: 'dashboard', label: 'Go to Dashboard', hint: 'page', icon: LucideLayoutDashboard, run: () => router.push('/dashboard') },
  { id: 'sites', label: 'Go to Sites', hint: 'page', icon: LucideServer, run: () => router.push('/sites') },
  { id: 'apps', label: 'Go to Apps', hint: 'page', icon: LucidePackage, run: () => router.push('/apps') },
  { id: 'deploy', label: 'Go to Deployment', hint: 'page', icon: LucideRocket, run: () => router.push('/deployment') },
  { id: 'cmd', label: 'Go to Command Runner', hint: 'page', icon: LucideTerminal, run: () => router.push('/command') },
  { id: 'clear-all', label: 'Clear cache (all sites)', hint: 'action', icon: LucideRefreshCw, run: async () => { for (const s of sites.value) await axios.post('/api/bench/sites/clear-cache', { site: s.replace(/^\*\s*/, '') }) } },
  { id: 'migrate-all', label: 'Migrate all sites', hint: 'action', icon: LucideDatabase, run: async () => { for (const s of sites.value) await axios.post('/api/bench/sites/migrate', { site: s.replace(/^\*\s*/, '') }) } },
  { id: 'backup-all', label: 'Backup all sites', hint: 'action', icon: LucideDownload, run: async () => { for (const s of sites.value) await axios.post('/api/bench/sites/backup', { site: s.replace(/^\*\s*/, '') }) } },
  { id: 'restart', label: 'Restart bench', hint: 'action', icon: LucidePlay, run: async () => { await axios.post('/api/deploy/restart', {}) } },
]

const filteredActions = computed(() => {
  const q = paletteQuery.value.toLowerCase().trim()
  if (!q) return actions
  return actions.filter(a => a.label.toLowerCase().includes(q) || a.hint.includes(q))
})

async function execAction(a: any) {
  showPalette.value = false
  paletteQuery.value = ''
  try { await a.run() } catch (e) { console.error(e) }
}

function runPalette() {
  if (filteredActions.value.length) execAction(filteredActions.value[0])
}

function goSite() {
  if (quickSite.value) router.push(`/sites/${encodeURIComponent(quickSite.value)}`)
}

watch(showPalette, (v) => {
  if (v) setTimeout(() => paletteInput.value?.focus(), 50)
})

function onKey(e: KeyboardEvent) {
  if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
    e.preventDefault()
    showPalette.value = true
  }
}

onMounted(async () => {
  window.addEventListener('keydown', onKey)
  try {
    const { data } = await axios.get('/api/bench/info')
    benchRoot.value = data.bench_root || ''
  } catch (e) { benchRoot.value = 'not connected' }
  try {
    const { data } = await axios.get('/api/bench/sites')
    sites.value = (data.stdout || '').split('\n').map(s => s.trim()).filter(s => s && !s.toLowerCase().startsWith('available sites'))
  } catch (e) {}
})

onBeforeUnmount(() => window.removeEventListener('keydown', onKey))

watch(collapsed, (v) => { localStorage.collapsed = String(v) })
</script>
