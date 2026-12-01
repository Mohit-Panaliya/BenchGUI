<template>
  <div>
    <div class="sticky top-0 z-10 shrink-0">
      <PageHeader>
        <div class="flex items-center justify-between w-full">
          <div>
            <h1 class="text-base font-semibold text-ink-gray-9">Sites</h1>
            <p class="text-xs text-ink-gray-5">Manage sites in this bench</p>
          </div>
          <Button variant="solid" @click="showCreate = true">
            <template #prefix><LucidePlus class="h-4 w-4" /></template>
            New site
          </Button>
        </div>
      </PageHeader>
    </div>

    <div class="p-5 space-y-4">
      <div v-if="loading" class="text-ink-gray-5 text-sm">Loading sites…</div>

      <div v-else class="bg-surface-white rounded-lg border border-outline-gray-2 shadow-sm overflow-hidden">
        <table class="w-full text-sm">
          <thead class="bg-surface-gray-1 border-b border-outline-gray-2">
            <tr>
              <th class="text-left px-4 py-2.5 font-medium text-ink-gray-6">Site</th>
              <th class="text-left px-4 py-2.5 font-medium text-ink-gray-6">Status</th>
              <th class="text-right px-4 py-2.5 font-medium text-ink-gray-6">Actions</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-outline-gray-2">
            <tr v-for="s in sites" :key="s" class="hover:bg-surface-gray-1 transition">
              <td class="px-4 py-3 font-mono text-ink-gray-9">{{ s }}</td>
              <td class="px-4 py-3">
                <span class="inline-flex items-center px-2 py-0.5 rounded text-xs font-medium bg-surface-green-2 text-ink-green-8">
                  {{ s.startsWith('*') ? 'default' : 'active' }}
                </span>
              </td>
              <td class="px-4 py-3">
                <div class="flex items-center justify-end gap-1.5">
                  <Button size="xs" variant="ghost" @click="openSite(s)">Open</Button>
                  <Button size="xs" variant="ghost" @click="migrate(s)">Migrate</Button>
                  <Button size="xs" variant="ghost" @click="backup(s)">Backup</Button>
                  <Button size="xs" variant="ghost" @click="clearCache(s)">Clear cache</Button>
                  <Button size="xs" variant="ghost" theme="red" @click="dropSite(s)">Drop</Button>
                </div>
              </td>
            </tr>
            <tr v-if="!sites.length">
              <td colspan="3" class="px-4 py-8 text-center text-ink-gray-5">No sites found.</td>
            </tr>
          </tbody>
        </table>
      </div>

      <div v-if="output" class="bg-surface-white rounded-lg border border-outline-gray-2 shadow-sm">
        <div class="px-5 py-3 border-b border-outline-gray-2">
          <h3 class="text-sm font-semibold text-ink-gray-9">Output</h3>
        </div>
        <pre class="p-4 text-xs whitespace-pre-wrap font-mono text-ink-gray-7 max-h-96 overflow-auto">{{ output }}</pre>
      </div>
    </div>

    <Dialog v-model="showCreate" title="Create new site">
      <div class="space-y-4">
        <FormControl label="Site name">
          <input v-model="newSite.site" class="w-full border border-outline-gray-2 rounded px-3 py-2 bg-surface-white text-ink-gray-9" placeholder="site.localhost" />
        </FormControl>
        <FormControl label="Admin password">
          <input v-model="newSite.admin_password" type="password" class="w-full border border-outline-gray-2 rounded px-3 py-2 bg-surface-white text-ink-gray-9" />
        </FormControl>
        <FormControl label="MariaDB root password">
          <input v-model="newSite.mariadb_root_password" type="password" class="w-full border border-outline-gray-2 rounded px-3 py-2 bg-surface-white text-ink-gray-9" />
        </FormControl>
      </div>
      <template #actions>
        <Button variant="subtle" @click="showCreate = false">Cancel</Button>
        <Button variant="solid" :loading="creating" @click="createSite">Create</Button>
      </template>
    </Dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { useRouter } from 'vue-router'
import axios from 'axios'
import { Button, Dialog, FormControl, PageHeader } from 'frappe-ui'
import LucidePlus from '~icons/lucide/plus'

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
