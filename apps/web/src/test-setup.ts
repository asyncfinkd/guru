import '@testing-library/jest-dom/vitest';
import './i18n';
import './gate-translations';

// jsdom does not implement scrolling; the router calls it on navigation.
window.scrollTo = () => {};
