import ru from "@guru/content/locales/ru.json";
import i18n from "i18next";
import { initReactI18next } from "react-i18next";

// Russian is the only locale for now; every UI string lives in packages/content/locales/ru.json.
void i18n.use(initReactI18next).init({
  lng: "ru",
  fallbackLng: "ru",
  resources: { ru: { translation: ru } },
  interpolation: { escapeValue: false },
});

export default i18n;
