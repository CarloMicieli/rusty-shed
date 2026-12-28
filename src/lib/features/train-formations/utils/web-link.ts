/** Whether the browser can open it as a page on the web, as the backend checks too */
export function isWebLink(link: string): boolean {
  return /^https?:\/\//i.test(link) && URL.canParse(link);
}
