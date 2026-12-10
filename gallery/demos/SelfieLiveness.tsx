import { View } from "nsh";
import { SelfieLiveness } from "ely/banking";

/** 0572 SelfieLiveness: proving a live face: the next move spelled on a dot-matrix strip, the camera beside it, a segmented ring filling as each move is caught. */
export function Demo() {
  return (
    <View class="gap-6">
      <SelfieLiveness src="" />
      <SelfieLiveness src="" variant="paper" size="large" />
    </View>
  );
}
