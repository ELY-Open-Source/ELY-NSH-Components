import { View } from "nsh";
import { InOutPoints } from "ely/video";

/** 1392 InOutPoints: the in and out points of a clip: a range rail, the in, out and length as a list, and keys to mark or clear them. */
export function Demo() {
  return (
    <View class="gap-6">
      <InOutPoints duration={42} points={[3.5, 18.25]} />
      <InOutPoints duration={42} points={[10, 30]} variant="cells" />
    </View>
  );
}
