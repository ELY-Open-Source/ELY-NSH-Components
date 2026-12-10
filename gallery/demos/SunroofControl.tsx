import { View } from "nsh";
import { SunroofControl } from "ely/car";

/** 1678 SunroofControl: the sunroof: closed, tilted, vented or open, and how far the shade is drawn. */
export function Demo() {
  return (
    <View class="gap-6">
      <SunroofControl position={1} shade={40} />
      <SunroofControl position={3} shade={100} variant="solid" />
    </View>
  );
}
