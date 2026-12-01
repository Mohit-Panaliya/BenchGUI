import frappeUIPreset from 'frappe-ui/tailwind'

export default {
  presets: [frappeUIPreset],
  content: ['./index.html', './src/**/*.{vue,ts,js}'],
  theme: { extend: {} },
  plugins: [],
}
