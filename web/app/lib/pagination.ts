export interface PageParams {
  limit?: number;
  after?: string;
  before?: string;
}

/** Reads the `after` / `before` cursors of a list page from its URL. */
export function pageParamsFromUrl(url: string, limit?: number): PageParams {
  const searchParams = new URL(url).searchParams;

  return {
    limit,
    after: searchParams.get("after") ?? undefined,
    before: searchParams.get("before") ?? undefined,
  };
}
