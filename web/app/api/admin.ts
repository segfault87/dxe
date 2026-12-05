import API from "../api";
import { toUtcIso8601 } from "../lib/datetime";
import type { PageParams } from "../lib/pagination";
import type {
  CancelBookingResponse,
  CreateAdHocPaymentRequest,
  CreateAdHocPaymentResponse,
  GetAdHocPaymentsResponse,
  CreateBookingRequest,
  CreateBookingResponse,
  CreateAdhocParkingRequest,
  CreateAdhocReservationRequest,
  CreateAdhocReservationResponse,
  GetAdhocParkingsResponse,
  GetAdhocReservationsResponse,
  GetBookingResponse,
  GetBookingsResponse,
  ModifyBookingResponse,
  ModifyBookingRequest,
  GetUsersResponse,
  GetGroupsResponse,
} from "../types/handlers/admin";
import type {
  AdHocPaymentId,
  AdhocParkingId,
  AdhocReservationId,
  BookingId,
  SpaceId,
  UnitId,
} from "../types/models/base";

const getBooking = (bookingId: BookingId) => {
  return API.get<GetBookingResponse>(`/admin/booking/${bookingId}`);
};

const pageQuery = (page?: PageParams) => {
  const params = new URLSearchParams();
  if (page?.limit) {
    params.set("limit", page.limit.toString());
  }
  if (page?.after) {
    params.set("after", page.after);
  }
  if (page?.before) {
    params.set("before", page.before);
  }
  return params.toString();
};

const withQuery = (path: string, query: string) =>
  query ? `${path}?${query}` : path;

const getBookings = (
  type: "complete" | "confirmed" | "pending" | "refund_pending" | "canceled",
  dateFrom?: Date,
  dateTo?: Date,
  page?: PageParams,
) => {
  let query = `type=${type}`;
  if (dateFrom) {
    query += `&date_from=${encodeURIComponent(toUtcIso8601(dateFrom))}`;
  }
  if (dateTo) {
    query += `&date_to=${encodeURIComponent(toUtcIso8601(dateTo))}`;
  }
  const paging = pageQuery(page);
  if (paging) {
    query += `&${paging}`;
  }

  return API.get<GetBookingsResponse>(`/admin/bookings?${query}`);
};

const createBooking = (data: CreateBookingRequest) => {
  return API.post<CreateBookingResponse>("/admin/bookings", data);
};

const getUsers = (page?: PageParams) => {
  return API.get<GetUsersResponse>(withQuery("/admin/users", pageQuery(page)));
};

const getGroups = (page?: PageParams) => {
  return API.get<GetGroupsResponse>(
    withQuery("/admin/groups", pageQuery(page)),
  );
};

// Server-side maximum page size.
const MAX_PAGE_SIZE = 100;

async function fetchAllPages<T>(
  fetchPage: (
    page: PageParams,
  ) => Promise<{ items: T[]; nextCursor: string | null }>,
): Promise<T[]> {
  const items: T[] = [];
  let after: string | undefined;
  do {
    const page = await fetchPage({ limit: MAX_PAGE_SIZE, after });
    items.push(...page.items);
    after = page.nextCursor ?? undefined;
  } while (after);
  return items;
}

/** Every user, for pickers; walks all pages. */
const getAllUsers = () =>
  fetchAllPages(async (page) => {
    const { data } = await getUsers(page);
    return { items: data.users, nextCursor: data.nextCursor };
  });

/** Every group, for pickers; walks all pages. */
const getAllGroups = () =>
  fetchAllPages(async (page) => {
    const { data } = await getGroups(page);
    return { items: data.groups, nextCursor: data.nextCursor };
  });

const modifyBooking = (bookingId: BookingId, data: ModifyBookingRequest) => {
  return API.put<ModifyBookingResponse>(`/admin/booking/${bookingId}`, data);
};

const getAdhocReservations = (unitId: UnitId) => {
  return API.get<GetAdhocReservationsResponse>(
    `/admin/adhoc-reservations?unit_id=${unitId}`,
  );
};

const createAdhocReservation = (data: CreateAdhocReservationRequest) => {
  return API.post<CreateAdhocReservationResponse>(
    "/admin/adhoc-reservations",
    data,
  );
};

const deleteAdhocReservation = (id: AdhocReservationId) => {
  return API.delete(`/admin/adhoc-reservation/${id}`);
};

const getAdhocParkings = (spaceId: SpaceId) => {
  return API.get<GetAdhocParkingsResponse>(
    `/admin/adhoc-parkings?space_id=${spaceId}`,
  );
};

const createAdhocParking = (data: CreateAdhocParkingRequest) => {
  return API.post("/admin/adhoc-parkings", data);
};

const deleteAdhocParking = (id: AdhocParkingId) => {
  return API.delete(`/admin/adhoc-parking/${id}`);
};

const cancelBooking = (id: BookingId) => {
  return API.delete<CancelBookingResponse>(`/admin/booking/${id}`);
}

const getAdHocPayments = () => {
  return API.get<GetAdHocPaymentsResponse>("/admin/adhoc-payments");
};

const createAdHocPayment = (data: CreateAdHocPaymentRequest) => {
  return API.post<CreateAdHocPaymentResponse>("/admin/adhoc-payments", data);
};

const cancelAdHocPayment = (id: AdHocPaymentId) => {
  return API.delete(`/admin/adhoc-payment/${id}`);
};

const AdminService = {
  cancelBooking,
  getAdHocPayments,
  createAdHocPayment,
  cancelAdHocPayment,
  createBooking,
  getBooking,
  getBookings,
  getUsers,
  getGroups,
  getAllUsers,
  getAllGroups,
  modifyBooking,
  getAdhocReservations,
  createAdhocReservation,
  deleteAdhocReservation,
  getAdhocParkings,
  createAdhocParking,
  deleteAdhocParking,
};

export default AdminService;
