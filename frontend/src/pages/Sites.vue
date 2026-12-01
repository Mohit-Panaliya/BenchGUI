<template>
  <div class="p-5 space-y-6">
    <PageHeader title="Sites" subtitle="Manage sites in this bench" />
    <div class="bg-surface-white rounded-lg shadow p-4">
      <div class="flex items-center justify-between mb-4">
        <h3 class="font-medium">Sites</h3>
        <Button variant="solid" @click="showCreate = true">New site</Button>
      </div>
      <div v-if="loading" class="text-ink-gray-5">Loading…</div>
      <ul v-else class="divide-y divide-gray-100">
        <li v-for="s in sites" :key="s" class="py-2 flex items-center justify-between">
          <span class="font-mono text-sm">{{ s }}</span>
          <div class="flex gap-2">
            <Button size="sm" @click="openSite(s)">Open</Button>
            <Button size="sm" variant="subtle" @click="migrate(s)">Migrate</Button>
            <Button size="sm" variant="subtle" @click="backup(s)">Backup</Button>
            <Button size="sm" variant="subtle" @click="clearCache(s)">Clear cache</Button>
            <Button size="sm" variant="danger" @click="dropSite(s)">Drop</Button>
          </div>
        </li>
        <li v-if="!sites.length" class="py-2 text-ink-gray-5">No sites found.</li>
      </ul>
    </div>

    <Dialog v-model="showCreate" title="Create new site">
      <div class="space-y-3">
        <FormControl label="Site name">
          <input v-model="newSite.site" class="w-full border rounded px-3 py-2" placeholder="site.localhost" />
        </FormControl>
        <FormControl label="Admin password">
          <input v-model="newSite.admin_password" type="password" class="w-full border rounded px-3 py-2" />
        </FormControl>
        <FormControl label="MariaDB root password">
          <input v-model="newSite.mariadb_root_password" type="password" class="w-full border rounded px-3 py-2" />
        </FormControl>
      </div>
      <template #actions>
        <Button variant="subtle" @click="showCreate = false">Cancel</Button>
        <Button variant="solid" :loading="creating" @click="createSite">Create</Button>
      </template>
    </Dialog>

    <div v-if="output" class="bg-surface-white rounded-lg shadow p-4"><h3 class="font-medium mb-3">Output</h3>
      <pre class="text-xs whitespace-pre-wrap font-mono max-h-96 overflow-auto">{{ output }}</pre>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { useRouter } from 'vue-router'
import axios from 'axios'
import { Button, Card, Dialog, FormControl, PageHeader } from 'frappe-ui'

const router = useRouter()
const sites = ref<string[]>([])
const loading = ref(true)
const showCreate = ref(false)
const creating = ref(false)
const output = ref('')
const newSite = ref({ site: '', admin_password: 'admin', mariadb_root_password: 'admin' })

function parseSites(stdout: string): string[] {
  return stdout.split('\n')
    .map(s => s.trim().replace(/^\*\s*/, ''))
    .filter(s => s && !s.toLowerCase().startsWith('available sites'))
}

async function load() {
  loading.value = true
  try {
    const { data } = await axios.get('/api/bench/sites')
    sites.value = parseSites(data.stdout || '')
  } catch (e: any) {
    output.value = e?.response?.data?.stderr || String(e)
  } finally { loading.value = false }
}

function openSite(name: string) { router.push(`/sites/${encodeURIComponent(name)}`) }

async function createSite() {
  creating.value = true
  try {
    const { data } = await axios.post('/api/bench/sites', newSite.value)
    output.value = data.stdout || data.stderr || ''
    showCreate.value = false
    await load()
  } catch (e: any) {
    output.value = e?.response?.data?.stderr || String(e)
  } finally { creating.value = false }
}

async function dropSite(site: string) {
  if (!confirm(`Drop site ${site}? This is destructive.`)) return
  try {
    const { data } = await axios.post('/api/bench/sites/drop', { site })
    output.value = data.stdout || data.stderr || ''
    await load()
  } catch (e: any) { output.value = e?.response?.data?.stderr || String(e) }
}

async function migrate(site: string) {
  output.value = `Migrating ${site}…`
  try {
    const { data } = await axios.post('/api/bench/sites/migrate', { site })
    output.value = data.stdout || data.stderr || ''
  } catch (e: any) { output.value = e?.response?.data?.stderr || String(e) }
}

async function backup(site: string) {
  try {
    const { data } = await axios.post('/api/bench/sites/backup', { site })
    output.value = data.stdout || data.stderr || ''
  } catch (e: any) { output.value = e?.response?.data?.stderr || String(e) }
}

async function clearCache(site: string) {
  try {
    const { data } = await axios.post('/api/bench/sites/clear-cache', { site })
    output.value = data.stdout || data.stderr || ''
  } catch (e: any) { output.value = e?.response?.data?.stderr || String(e) }
}

onMounted(load)
</script>
