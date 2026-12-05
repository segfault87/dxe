import { useMemo, useState } from "react";
import { useNavigate } from "react-router";

import type { Route } from "./+types/AdhocReservations";
import AdminService from "../../api/admin";
import { DEFAULT_UNIT_ID } from "../../constants";
import { toLocalInputValue, toUtcIso8601 } from "../../lib/datetime";
import { defaultErrorHandler, loaderErrorHandler } from "../../lib/error";
import type { AdhocReservationId } from "../../types/models/base";
import type { AdhocReservation } from "../../types/models/booking";
import type { GroupWithUsers } from "../../types/models/group";
import type { SelfUser } from "../../types/models/user";

interface LoaderData {
  reservations: AdhocReservation[];
  users: SelfUser[];
  groups: GroupWithUsers[];
}

export async function clientLoader({
  request,
}: Route.ClientLoaderArgs): Promise<LoaderData> {
  try {
    const [result, users, groups] = await Promise.all([
      AdminService.getAdhocReservations(DEFAULT_UNIT_ID),
      AdminService.getAllUsers(),
      AdminService.getAllGroups(),
    ]);

    return {
      reservations: result.data.reservations,
      users,
      groups,
    };
  } catch (error) {
    throw loaderErrorHandler(error, request.url);
  }
}

export default function AdhocReservations({
  loaderData,
}: Route.ComponentProps) {
  const { reservations, users, groups } = loaderData;
  const navigate = useNavigate();

  const deleteReservation = async (reservationId: AdhocReservationId) => {
    if (!confirm("정말로 삭제하시겠습니까?")) {
      return;
    }

    try {
      await AdminService.deleteAdhocReservation(reservationId);
      navigate(0);
    } catch (error) {
      defaultErrorHandler(error);
    }
  };

  const [customerId, setCustomerId] = useState("");
  const [startTime, setStartTime] = useState(() => {
    const date = new Date();
    date.setHours(date.getHours() + 1, 0, 0, 0);
    return toLocalInputValue(date);
  });
  const [desiredHours, setDesiredHours] = useState("2");
  const [expiresAt, setExpiresAt] = useState("");
  const [remark, setRemark] = useState("");
  const [isSubmitting, setSubmitting] = useState(false);

  const sortedUsers = useMemo(
    () => [...users].sort((a, b) => a.name.localeCompare(b.name)),
    [users],
  );
  const sortedGroups = useMemo(
    () => [...groups].sort((a, b) => a.name.localeCompare(b.name)),
    [groups],
  );

  const parseLocal = (value: string) => {
    const date = new Date(value);
    return isNaN(date.getTime()) ? null : date;
  };
  const timeFrom = useMemo(() => parseLocal(startTime), [startTime]);
  const expiresAtDate = useMemo(() => parseLocal(expiresAt), [expiresAt]);
  const hours = parseInt(desiredHours);

  const createReservation = async () => {
    if (!customerId) {
      alert("고객을 선택해 주세요.");
      return;
    }
    if (!timeFrom) {
      alert("시작시간을 입력해 주세요.");
      return;
    }
    if (!(hours > 0)) {
      alert("이용시간을 확인해 주세요.");
      return;
    }
    if (expiresAt && !expiresAtDate) {
      alert("만료시간을 확인해 주세요.");
      return;
    }

    const customer =
      users.find((v) => v.id === customerId) ??
      groups.find((v) => v.id === customerId);

    const message = [
      `고객: ${customer?.name ?? customerId}`,
      `시간: ${timeFrom.toLocaleString()} (${hours}시간)`,
      expiresAtDate
        ? `만료: ${expiresAtDate.toLocaleString()}`
        : "만료시간 없음",
      "",
      "임의 예약을 생성하시겠습니까?",
    ].join("\n");

    if (!confirm(message)) {
      return;
    }

    setSubmitting(true);
    try {
      await AdminService.createAdhocReservation({
        unitId: DEFAULT_UNIT_ID,
        customerId,
        timeFrom: toUtcIso8601(timeFrom),
        desiredHours: hours,
        expiresAt: expiresAtDate ? toUtcIso8601(expiresAtDate) : null,
        remark: remark.trim().length === 0 ? null : remark.trim(),
      });

      navigate(0);
    } catch (error) {
      defaultErrorHandler(error);
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <>
      <h2>임의 예약 목록</h2>
      <table>
        <tr>
          <th>고객명</th>
          <th>시작시간</th>
          <th>종료시간</th>
          <th>임시</th>
          <th>비고</th>
          <th>동작</th>
        </tr>
        {reservations.map((v) => (
          <tr key={v.id}>
            <td>{v.holder.name}</td>
            <td>{new Date(v.reservationStart).toLocaleString()}</td>
            <td>{new Date(v.reservationEnd).toLocaleString()}</td>
            <td>
              {v.deletedAt ? new Date(v.deletedAt).toLocaleString() : "-"}
            </td>
            <td>{v.remark ?? ""}</td>
            <td>
              <button
                className="primary"
                onClick={() => deleteReservation(v.id)}
              >
                삭제
              </button>
            </td>
          </tr>
        ))}
      </table>
      <h2>새 예약 생성</h2>
      고객:{" "}
      <select value={customerId} onChange={(e) => setCustomerId(e.target.value)}>
        <option value="">선택</option>
        <optgroup label="개인">
          {sortedUsers.map((u) => (
            <option key={u.id} value={u.id}>
              {u.name} ({u.id})
            </option>
          ))}
        </optgroup>
        <optgroup label="그룹">
          {sortedGroups.map((g) => (
            <option key={g.id} value={g.id}>
              {g.name}
            </option>
          ))}
        </optgroup>
      </select>
      <br />
      시작시간:{" "}
      <input
        type="datetime-local"
        step={3600}
        value={startTime}
        onChange={(e) => setStartTime(e.target.value)}
      />{" "}
      이용시간:{" "}
      <input
        type="number"
        min={1}
        value={desiredHours}
        onChange={(e) => setDesiredHours(e.target.value)}
      />
      시간
      {timeFrom && hours > 0 ? (
        <>
          {" "}
          (종료:{" "}
          {new Date(
            timeFrom.getTime() + hours * 60 * 60 * 1000,
          ).toLocaleString()}
          )
        </>
      ) : null}
      <br />
      만료시간:{" "}
      <input
        type="datetime-local"
        value={expiresAt}
        onChange={(e) => setExpiresAt(e.target.value)}
      />{" "}
      {expiresAt ? (
        <button onClick={() => setExpiresAt("")}>지우기</button>
      ) : (
        <small>(미입력시 만료되지 않음)</small>
      )}
      <br />
      비고:{" "}
      <input
        type="text"
        value={remark}
        onChange={(e) => setRemark(e.target.value)}
      />
      <br />
      <br />
      <button
        className="primary"
        disabled={isSubmitting}
        onClick={createReservation}
      >
        생성
      </button>
    </>
  );
}
