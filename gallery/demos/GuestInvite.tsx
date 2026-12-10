import { View } from "nsh";
import { GuestInvite } from "ely/video";

/** 1496 GuestInvite: inviting a guest onto the stream: the invite form with their role, and the join link as a code to scan or copy. */
export function Demo() {
  return (
    <View class="gap-6">
      <GuestInvite link="https://live.example/join/harbour-talk" />
    </View>
  );
}
