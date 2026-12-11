import { View } from "nsh";
import { ReserveMargin } from "ely/energy";

/** 2310 ReserveMargin: spinning reserve: the reserve on a dial against twice the requirement, a lamp while it covers the requirement, and its trend. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReserveMargin reserve={820} required={600} trend={[910, 880, 760, 700, 820]} />
      <ReserveMargin reserve={420} required={600} trend={[690, 640, 560, 470, 420]} variant="meter" />
    </View>
  );
}
