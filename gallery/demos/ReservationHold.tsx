import { View } from "nsh";
import { ReservationHold } from "ely/travel";
import { sample } from "../samples/travel";

/** 1776 ReservationHold: a vehicle held for the user: what is held, the time left to reach it, a key to hold it longer, and a cancel that asks first. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReservationHold vehicle={sample.held_vehicle} until={sample.held_until} />
      <ReservationHold vehicle={sample.held_vehicle} until={sample.held_until} variant="inline" />
    </View>
  );
}
