import type { Route } from "./+types/BookingDetails";
import AdminService from "../../api/admin";
import Section from "../../components/Section";
import type {
  AudioRecording,
  BookingWithPayments,
  TelemetryEntry,
} from "../../types/models/booking";
import type {
  TossPaymentsTransactionRecord,
  Transaction,
} from "../../types/models/payment";

function formatPrice(price: number | null | undefined): string {
  return price == null ? "-" : `${price.toLocaleString()}원`;
}

function formatDate(date: string | null | undefined): string {
  return date ? new Date(date).toLocaleString() : "-";
}

function TransactionInfo({ transaction }: { transaction: Transaction | null }) {
  if (transaction?.cash) {
    const tx = transaction.cash;
    return (
      <ul>
        <li>결제 수단 : 계좌이체</li>
        <li>입금자명 : {tx.depositorName}</li>
        <li>금액 : {formatPrice(tx.price)}</li>
        <li>입금 확인 : {formatDate(tx.confirmedAt)}</li>
        <li>환불 요청 : {tx.isRefundRequested ? "예" : "아니오"}</li>
        {tx.isRefundRequested || tx.isRefunded ? (
          <>
            <li>환불 계좌 : {tx.refundAccount ?? "-"}</li>
            <li>환불액 : {formatPrice(tx.refundPrice)}</li>
            <li>환불 일시 : {formatDate(tx.refundedAt)}</li>
          </>
        ) : null}
        <li>환불 완료 : {tx.isRefunded ? "예" : "아니오"}</li>
      </ul>
    );
  }

  if (transaction?.tossPayments) {
    const tx = transaction.tossPayments;
    return (
      <ul>
        <li>결제 수단 : 토스페이먼츠</li>
        <li>금액 : {formatPrice(tx.price)}</li>
        <li>결제 확인 : {formatDate(tx.confirmedAt)}</li>
        {tx.isRefunded ? (
          <>
            <li>환불액 : {formatPrice(tx.refundPrice)}</li>
            <li>환불 일시 : {formatDate(tx.refundedAt)}</li>
          </>
        ) : null}
        <li>환불 완료 : {tx.isRefunded ? "예" : "아니오"}</li>
      </ul>
    );
  }

  return <p>결제 정보가 없습니다.</p>;
}

function TossPaymentsTransactionTable({
  records,
}: {
  records: TossPaymentsTransactionRecord[];
}) {
  return (
    <table>
      <thead>
        <tr>
          <th>구분</th>
          <th>주문 ID</th>
          <th>결제 키</th>
          <th>금액</th>
          <th>생성</th>
          <th>결제 확인</th>
          <th>환불액</th>
          <th>환불 일시</th>
        </tr>
      </thead>
      <tbody>
        {records.map((r) => (
          <tr key={r.id}>
            <td>{r.kind === "BOOKING" ? "예약" : "변경"}</td>
            <td>
              <code>{r.id}</code>
            </td>
            <td>
              <code>{r.paymentKey ?? "-"}</code>
            </td>
            <td>{formatPrice(r.price)}</td>
            <td>{formatDate(r.createdAt)}</td>
            <td>{formatDate(r.confirmedAt)}</td>
            <td>{formatPrice(r.refundPrice)}</td>
            <td>{formatDate(r.refundedAt)}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

interface LoaderData {
  booking: BookingWithPayments;
  tossPaymentsTransactions: TossPaymentsTransactionRecord[];
  telemetryEntries: TelemetryEntry[];
  audioRecording: AudioRecording | null;
}

export async function clientLoader({
  params,
}: Route.ClientLoaderArgs): Promise<LoaderData> {
  if (!params.bookingId) {
    throw new Error("bookingId is not supplied");
  }

  const result = await AdminService.getBooking(params.bookingId);

  return {
    booking: result.data.booking,
    tossPaymentsTransactions: result.data.tossPaymentsTransactions,
    telemetryEntries: result.data.telemetryEntries,
    audioRecording: result.data.audioRecording,
  };
}

export default function BookingDetails({ loaderData }: Route.ComponentProps) {
  const { booking, tossPaymentsTransactions, telemetryEntries, audioRecording } =
    loaderData;

  return (
    <>
      <Section id="booking-info" title="예약 정보">
        <ul>
          <li>ID: {booking.booking.id}</li>
          <li>
            예약시간: {new Date(booking.booking.bookingStart).toLocaleString()}{" "}
            - {new Date(booking.booking.bookingEnd).toLocaleString()}
          </li>
          <li>예약자 : {booking.booking.holder.name}</li>
          <li>고객명 : {booking.booking.customer.name}</li>
          <li>상태 : {booking.booking.status}</li>
        </ul>
      </Section>
      <Section id="transaction" title="결제 정보">
        <TransactionInfo transaction={booking.transaction} />
        {tossPaymentsTransactions.length > 0 ? (
          <TossPaymentsTransactionTable records={tossPaymentsTransactions} />
        ) : null}
      </Section>
      <Section id="telemetry" title="측정 데이터">
        {telemetryEntries.map((v) => (
          <img
            className="telemetry-plot"
            src={`/api/admin/booking/${booking.booking.id}/telemetry?type=${v.type}`}
            key={v.type}
            alt={v.type}
          />
        ))}
      </Section>
      {audioRecording ? (
        <Section id="recirdubg" title="음원 파일">
          <a href={audioRecording.url}>다운로드</a>
        </Section>
      ) : null}
    </>
  );
}
