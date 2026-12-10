import { View } from "nsh";
import { GuestAccess } from "ely/home";

/** 1532 GuestAccess: a guest's access: the door code to copy, the day it lapses, and a key to revoke it. */
export function Demo() {
  return (
    <View class="gap-6">
      <GuestAccess code="482913" until="2026-12-20" />
      <GuestAccess code="907155" until="2027-01-04" variant="frame" />
    </View>
  );
}
