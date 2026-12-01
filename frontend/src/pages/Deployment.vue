<template>
  <div>
    <div class="sticky top-0 z-10 shrink-0">
      <PageHeader>
        <div class="flex items-center justify-between w-full">
          <div>
            <h1 class="text-base font-semibold text-ink-gray-9">Deployment</h1>
            <p class="text-xs text-ink-gray-5">Production, SSL, nginx, supervisor</p>
          </div>
        </div>
      </PageHeader>
    </div>

    <div class="p-5 space-y-4">
      <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
        <div class="bg-surface-white rounded-lg border border-outline-gray-2 shadow-sm">
          <div class="px-5 py-3 border-b border-outline-gray-2">
            <h3 class="text-sm font-semibold text-ink-gray-9">Production</h3>
          </div>
          <div class="p-4 space-y-3">
            <p class="text-xs text-ink-gray-5">Enable/disable production (supervisor + nginx).</p>
            <div class="flex gap-2">
              <Button variant="solid" theme="green" @click="run('production/enable', {})">Enable production</Button>
              <Button variant="solid" theme="red" @click="run('production/disable', {})">Disable production</Button>
            </div>
          </div>
        </div>

        <div class="bg-surface-white rounded-lg border border-outline-gray-2 shadow-sm">
          <div class="px-5 py-3 border-b border-outline-gray-2">
            <h3 class="text-sm font-semibold text-ink-gray-9">Restart</h3>
          </div>
          <div class="p-4 space-y-3">
            <p class="text-xs text-ink-gray-5">Restart supervisor processes.</p>
            <Button variant="solid" @click="run('restart', {})">Restart</Button>
          </div>
        </div>

        <div class="bg-surface-white rounded-lg border border-outline-gray-2 shadow-sm">
          <div class="px-5 py-3 border-b border-outline-gray-2">
            <h3 class="text-sm font-semibold text-ink-gray-9">Nginx port</h3>
          </div>
          <div class="p-4 flex gap-2 items-end">
            <FormControl label="Port" type="text" v-model="nginxPort" placeholder="80" class="flex-1" />
            <Button @click="run('nginx-port', { port: nginxPort })">Set</Button>
          </div>
        </div>

        <div class="bg-surface-white rounded-lg border border-outline-gray-2 shadow-sm">
          <div class="px-5 py-3 border-b border-outline-gray-2">
            <h3 class="text-sm font-semibold text-ink-gray-9">URL root</h3>
          </div>
          <div class="p-4 flex gap-2 items-end">
            <FormControl label="Site" type="text" v-model="urlSite" placeholder="site name" class="flex-1" />
            <FormControl label="URL root" type="text" v-model="urlRoot" placeholder="https://example.com" class="flex-1" />
            <Button @click="run('url-root', { site: urlSite, url: urlRoot })">Set</Button>
          </div>
        </div>

        <div class="bg-surface-white rounded-lg border border-outline-gray-2 shadow-sm">
          <div class="px-5 py-3 border-b border-outline-gray-2">
            <h3 class="text-sm font-semibold text-ink-gray-9">SSL certificate</h3>
          </div>
          <div class="p-4 space-y-2">
            <FormControl label="Site" type="text" v-model="ssl.site" placeholder="site name" />
            <FormControl label="Certificate path" type="text" v-model="ssl.certificate" placeholder="certificate path" />
            <FormControl label="Private key path" type="text" v-model="ssl.key" placeholder="private key path" />
            <Button @click="run('ssl', ssl)">Set SSL</Button>
          </div>
        </div>

        <div class="bg-surface-white rounded-lg border border-outline-gray-2 shadow-sm">
          <div class="px-5 py-3 border-b border-outline-gray-2">
            <h3 class="text-sm font-semibold text-ink-gray-9">Renew Let's Encrypt</h3>
          </div>
          <div class="p-4 space-y-2">
            <FormControl label="Site" type="text" v-model="renew.site" placeholder="site name" />
            <FormControl label="Email" type="text" v-model="renew.email" placeholder="email (optional)" />
            <Button @click="run('renew-letsencrypt', renew)">Renew</Button>
          </div>
        </div>

        <div class="bg-surface-white rounded-lg border border-outline-gray-2 shadow-sm">
          <div class="px-5 py-3 border-b border-outline-gray-2">
            <h3 class="text-sm font-semibold text-ink-gray-9">Setup component</h3>
          </div>
          <div class="p-4 flex gap-2 items-end">
            <FormControl label="Component" type="select" v-model="setupComp" :options="setupOptions" class="flex-1" />
            <Button @click="run('setup', { component: setupComp })">Run setup</Button>
          </div>
        </div>

        <div class="bg-surface-white rounded-lg border border-outline-gray-2 shadow-sm">
          <div class="px-5 py-3 border-b border-outline-gray-2">
            <h3 class="text-sm font-semibold text-ink-gray-9">SocketIO</h3>
          </div>
          <div class="p-4">
            <Button @click="run('socketio', {})">Start socketio</Button>
          </div>
        </div>
      </div>

      <div v-if="output" class="bg-surface-white rounded-lg border border-outline-gray-2 shadow-sm">
        <div class="px-5 py-3 border-b border-outline-gray-2">
          <h3 class="text-sm font-semibold text-ink-gray-9">Output</h3>
        </div>
        <pre class="p-4 text-xs whitespace-pre-wrap font-mono text-ink-gray-7 max-h-96 overflow-auto">{{ output }}</pre>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import axios from 'axios'
import { Button, FormControl, PageHeader } from 'frappe-ui'

const output = ref('')
const nginxPort = ref('80')
const urlSite = ref('')
const urlRoot = ref('')
const ssl = ref({ site: '', certificate: '', key: '' })
const renew = ref({ site: '', email: '' })
const setupComp = ref('nginx')
const setupOptions = [
  { label: 'nginx', value: 'nginx' },
  { label: 'supervisor', value: 'supervisor' },
  { label: 'redis', value: 'redis' },
  { label: 'mariadb', value: 'mariadb' },
  { label: 'socketio', value: 'socketio' },
  { label: 'backups', value: 'backups' },
  { label: 'lets-encrypt', value: 'lets-encrypt' },
]

async function run(path: string, body: any) {
  try {
    const { data } = await axios.post('/api/deploy/' + path, body)
    output.value = data.stdout || data.stderr || ''
  } catch (e: any) {
    output.value = e?.response?.data?.stderr || String(e)
  }
}
</script>
