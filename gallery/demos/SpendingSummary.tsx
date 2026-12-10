import { View } from "nsh";
import { SpendingSummary } from "ely/banking";

/** 0479 SpendingSummary: what was spent this week, month or year against the budget, a bar of the budget used and a trace of the days. */
export function Demo() {
  return (
    <View class="gap-6">
      <SpendingSummary spent={[312.4, 1840.75, 19422.1]} budgets={[500, 2400, 28000]} daily={[42, 18, 96, 12, 0, 64, 80]} currency="USD" />
      <SpendingSummary spent={[312.4, 1840.75, 19422.1]} budgets={[500, 2400, 28000]} daily={[42, 18, 96, 12, 0, 64, 80]} currency="USD" variant="cells" />
    </View>
  );
}
