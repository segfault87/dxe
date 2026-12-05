import type {
  BookingAttachmentId,
  DateTime,
  IdentityId,
  SpaceId,
  UnitId,
  UserId,
} from "../models/base";
import type {
  AdhocParking,
  AdhocReservation,
  AudioRecording,
  Booking,
  BookingWithPayments,
  TelemetryEntry,
} from "../models/booking";
import type { GroupWithUsers } from "../models/group";
import type {
  AdHocPaymentWithUrl,
  CashTransaction,
  TossPaymentsTransactionRecord,
  Transaction,
} from "../models/payment";
import type { SelfUser } from "../models/user";

export interface GetBookingResponse {
  booking: BookingWithPayments;
  tossPaymentsTransactions: TossPaymentsTransactionRecord[];
  telemetryEntries: TelemetryEntry[];
  audioRecording: AudioRecording | null;
}

export interface PageCursors {
  prevCursor: string | null;
  nextCursor: string | null;
}

export interface GetBookingsResponse extends PageCursors {
  bookings: BookingWithPayments[];
}

export type BookingAction = "CONFIRM" | "REFUND" | "CANCEL";

export interface ModifyBookingRequest {
  action: BookingAction;
}

export interface ModifyBookingResponse {
  booking: Booking;
  cashTransaction: CashTransaction;
}

export interface GetAdhocReservationsResponse {
  reservations: AdhocReservation[];
}

export interface CreateAdhocReservationRequest {
  unitId: UnitId;
  customerId: IdentityId;
  timeFrom: DateTime;
  desiredHours: number;
  expiresAt: DateTime | null;
  remark: string | null;
  attachmentIds?: BookingAttachmentId[];
}

export interface CreateAdhocReservationResponse {
  reservation: AdhocReservation;
}

export interface CreateBookingRequest {
  unitId: UnitId;
  holderId: UserId;
  customerId: IdentityId;
  timeFrom: DateTime;
  desiredHours: number;
  attachmentIds?: BookingAttachmentId[];
  skipPayment: boolean;
  depositorName?: string | null;
  price?: number | null;
}

export interface CreateBookingResponse {
  booking: Booking;
  cashTransaction: CashTransaction | null;
}

export interface GetGroupsResponse extends PageCursors {
  groups: GroupWithUsers[];
}

export interface GetUsersResponse extends PageCursors {
  users: SelfUser[];
}

export interface GetAdhocParkingsResponse {
  parkings: AdhocParking[];
}

export interface CreateAdhocParkingRequest {
  spaceId: SpaceId;
  timeFrom: DateTime;
  desiredHours: number;
  licensePlateNumber: string;
}

export interface CancelBookingResponse {
  transaction: Transaction | null;
}

export interface CreateAdHocPaymentRequest {
  amount: number;
  recipientId: IdentityId;
  note: string;
}

export interface CreateAdHocPaymentResponse {
  payment: AdHocPaymentWithUrl;
}

export interface GetAdHocPaymentsResponse {
  payments: AdHocPaymentWithUrl[];
}
