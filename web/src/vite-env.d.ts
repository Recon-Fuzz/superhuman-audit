/// <reference types="vite/client" />

interface ImportMetaEnv {
  readonly VITE_OPENROUTER_KEY?: string;
  readonly VITE_SIMILAR_BUGS_URL?: string;
}

interface ImportMeta {
  readonly env: ImportMetaEnv;
}
