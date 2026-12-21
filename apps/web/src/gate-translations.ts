import ru from 'virtual:guru-locale/gate';
import i18n from './i18n';

// The gate route is lazy. Both dictionaries belong to its views (including reports).
i18n.addResourceBundle('ru', 'translation', ru, true, true);
