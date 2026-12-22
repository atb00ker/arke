/** Sets the browser tab title to `Arke | <page>`. React hoists `<title>` into `<head>`. */
export function PageTitle({ page }: { page?: string }) {
  return <title>{page ? `Arke | ${page}` : "Arke"}</title>;
}
