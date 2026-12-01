import frappeUIPreset from 'frappe-ui/tailwind'
import { content as frappeUIContent } from 'frappe-ui/tailwind'

export default {
  presets: [frappeUIPreset],
  content: [...frappeUIContent, './index.html', './src/**/*.{vue,ts,js}'],
  theme: { extend: {} },
  plugins: [],
}
