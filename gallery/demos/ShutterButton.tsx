import { View } from "nsh";
import { ShutterButton } from "ely/video";

/** 1445 ShutterButton: the shutter key with the shots taken so far and a lamp that lights while the camera is ready. */
export function Demo() {
  return (
    <View class="gap-6">
      <ShutterButton shots={128} live />
      <ShutterButton shots={4} variant="outline" />
    </View>
  );
}
