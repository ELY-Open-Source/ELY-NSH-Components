import { View } from "nsh";
import { NotifyAction } from "ely/home";
import { sample } from "../samples/home";

/** 1586 NotifyAction: send a notice: to whom, by push, text or email, and the message. */
export function Demo() {
  return (
    <View class="gap-6">
      <NotifyAction people={sample.members} chosen={sample.members_chosen} message="Garage left open" />
      <NotifyAction people={sample.members} chosen={sample.members_chosen} message="" variant="accent" />
    </View>
  );
}
