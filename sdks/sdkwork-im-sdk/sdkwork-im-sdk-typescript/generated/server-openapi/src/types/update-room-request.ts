export interface UpdateRoomRequest {
  /** New room capacity bounded by the room kind default and not below the active member count. */
  maxMembers: number;
}
