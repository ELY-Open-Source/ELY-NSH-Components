import { View } from "nsh";
import { PassengerScreen } from "ely/car";
import { sample } from "../samples/car";

/** 1660 PassengerScreen: the passenger's screen: the video it plays, and a switch that hides it from the driver. */
export function Demo() {
  return (
    <View class="gap-6">
      <PassengerScreen src={sample.video} title={sample.video_title} checked />
      <PassengerScreen src={sample.video} title={sample.video_title} variant="bare" />
    </View>
  );
}
