import { View } from "nsh";
import { StatementViewer } from "ely/banking";

/** 0486 StatementViewer: a month's statement: the month picked above, its pages read in place, the file downloaded with one key. */
export function Demo() {
  return (
    <View class="gap-6">
      <StatementViewer month="2026-04" pages={[]} />
      <StatementViewer month="2026-03" pages={[]} variant="single" />
    </View>
  );
}
