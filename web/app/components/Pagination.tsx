import { Link } from "react-router";

import type { PageCursors } from "../types/handlers/admin";

export default function Pagination({ prevCursor, nextCursor }: PageCursors) {
  return (
    <p>
      {prevCursor ? (
        <>
          <Link to={`?before=${encodeURIComponent(prevCursor)}`}>이전</Link>{" "}
        </>
      ) : null}
      {nextCursor ? (
        <Link to={`?after=${encodeURIComponent(nextCursor)}`}>다음</Link>
      ) : null}
    </p>
  );
}
