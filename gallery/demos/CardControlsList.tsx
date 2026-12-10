import { View } from "nsh";
import { CardControlsList } from "ely/banking";

/** 0519 CardControlsList: where a card works: online, contactless, cash machines, abroad and magnetic stripe, each switched on its own line. */
export function Demo() {
  return (
    <View class="gap-6">
      <CardControlsList on={[0, 1, 2]} />
      <CardControlsList on={[1]} variant="rail" size="small" />
    </View>
  );
}
