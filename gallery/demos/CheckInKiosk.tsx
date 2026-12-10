import { View } from "nsh";
import { CheckInKiosk } from "ely/medical";
import { sample } from "../samples/medical";

/** 0843 CheckInKiosk: checking in at a kiosk: by booking code typed in cells or by scanning the code from the confirmation, then the last name to match, and a check-in key once both are in. */
export function Demo() {
  return (
    <View class="gap-6">
      <CheckInKiosk src={sample.camera} />
      <CheckInKiosk src={sample.camera} variant="pin" size="large" />
    </View>
  );
}
