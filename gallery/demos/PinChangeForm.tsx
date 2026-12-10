import { View } from "nsh";
import { PinChangeForm } from "ely/banking";

/** 0518 PinChangeForm: a new card PIN: the current one, the new one and the new one again, each in masked cells; a mismatch is named before it is sent. */
export function Demo() {
  return (
    <View class="gap-6">
      <PinChangeForm length={4} />
      <PinChangeForm length={6} variant="bare" size="small" />
    </View>
  );
}
