import { View } from "nsh";
import { HitIndicator } from "ely/game";

/** 2080 HitIndicator: where the last hits came from: a ring of eight sectors lit by how hard each side was hit, and the hardest side named. */
export function Demo() {
  return (
    <View class="gap-6">
      <HitIndicator sides={[0, 0.2, 0.9, 0.4, 0, 0, 0, 0]} />
      <HitIndicator sides={[0.7, 0, 0, 0, 0, 0, 0.3, 0.5]} variant="outline" />
    </View>
  );
}
