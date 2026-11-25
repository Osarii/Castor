export function landingUrl(current: string, path: string) {
  const url = new URL(current);
  url.pathname = path;
  return url.toString();
}

export function isDirectoryListing(page: { title: string; elements?: { text: string }[] }) {
  return /Index of \/|Directory listing for \/|<title>Directory listing/i.test(
    page.title + " " + (page.elements?.map((element) => element.text).join(" ") ?? ""),
  );
}
