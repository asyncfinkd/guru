// Production build of the React picker fixture with the application's Vite
// configuration (plugins, locale chunks and same-origin `/api` preview proxy).
import { fileURLToPath } from 'node:url';
import { mergeConfig } from 'vite';

import base from '../../vite.config';

export default mergeConfig(base, {
  root: fileURLToPath(new URL('../..', import.meta.url)),
  build: {
    outDir: process.env.GURU_PICKER_REACT_DIST || 'dist/product-picker-fixture',
    emptyOutDir: true,
    rollupOptions: {
      input: fileURLToPath(new URL('./index.html', import.meta.url)),
    },
  },
  preview: { host: '127.0.0.1', strictPort: true },
});
