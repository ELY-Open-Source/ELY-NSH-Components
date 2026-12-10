import { View } from "nsh";
import { TelehealthRoom } from "ely/medical";
import { sample } from "../samples/medical";

/** 0845 TelehealthRoom: a video visit: the clinician and patient tiles with who is speaking and who is muted, the call keys docked under them, and the elapsed time. */
export function Demo() {
  return (
    <View class="gap-6">
      <TelehealthRoom names={sample.call_names} sources={[sample.stream, ""]} started={Date.now() - 420000} />
      <TelehealthRoom names={sample.call_names} sources={[sample.stream, ""]} speaker={1} started={Date.now() - 60000} variant="grid" />
    </View>
  );
}
