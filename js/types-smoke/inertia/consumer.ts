// A consumer that only imports the Inertia entry point still gets `$t` on every component.
import { i18nPlugin } from '@went.tf/laravel-rust-i18n/inertia/vue';
import type { ComponentCustomProperties } from 'vue';

declare const component: ComponentCustomProperties;

const text: string = component.$t('profile.title', { count: 1 });

export { i18nPlugin, text };
