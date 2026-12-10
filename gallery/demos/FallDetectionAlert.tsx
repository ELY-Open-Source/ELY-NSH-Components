import { View } from "nsh";
import { FallDetectionAlert } from "ely/medical";
import { sample } from "../samples/medical";

/** 0930 FallDetectionAlert: a fall detected by a wearable: where and when as a notification with a key to call help now, a countdown to the automatic call, and a key held to say all is well. */
export function Demo() {
  return (
    <View class="gap-6">
      <FallDetectionAlert place={sample.fall_place} time="09:41" target={Date.now() + 30000} />
      <FallDetectionAlert place={sample.fall_place} time="09:41" target={Date.now() + 30000} variant="row" />
    </View>
  );
}
