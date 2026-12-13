import { createContext } from 'react';

/** «Редактировать» shows the inline editors; «Предпросмотр» only the values. */
export const PreviewMode = createContext(false);

/** Uploads a picked image; resolves to the value the image field keeps (docs «Image upload»). */
export const BlogUpload = createContext<
  ((file: File) => Promise<string>) | null
>(null);
