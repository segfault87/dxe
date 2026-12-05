import type { Route } from "./+types/Users";
import AdminService from "../../api/admin";
import type { SelfUser } from "../../types/models/user";
import Pagination from "../../components/Pagination";
import { loaderErrorHandler } from "../../lib/error";
import { pageParamsFromUrl } from "../../lib/pagination";
import type { PageCursors } from "../../types/handlers/admin";

const ITEMS_PER_PAGE = 50;

interface LoaderData extends PageCursors {
  users: SelfUser[];
}

export async function clientLoader({
  request,
}: Route.ClientLoaderArgs): Promise<LoaderData> {
  try {
    const result = await AdminService.getUsers(
      pageParamsFromUrl(request.url, ITEMS_PER_PAGE),
    );

    return {
      users: result.data.users,
      prevCursor: result.data.prevCursor,
      nextCursor: result.data.nextCursor,
    };
  } catch (error) {
    throw loaderErrorHandler(error, request.url);
  }
}

export default function PendingBookings({ loaderData }: Route.ComponentProps) {
  const { users, prevCursor, nextCursor } = loaderData;

  return (
    <>
      <h2>전체 이용자 목록</h2>
      <table>
        <tr>
          <th>아이디</th>
          <th>이름</th>
          <th>가입일시</th>
          <th>차량번호</th>
        </tr>
        {users.map((e) => (
          <tr key={e.id}>
            <td>{e.id}</td>
            <td>{e.name}</td>
            <td>{new Date(e.createdAt).toLocaleString()}</td>
            <td>{e.licensePlateNumber ?? ""}</td>
          </tr>
        ))}
      </table>
      <Pagination prevCursor={prevCursor} nextCursor={nextCursor} />
    </>
  );
}
