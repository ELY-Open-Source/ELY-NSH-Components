import { View } from "nsh";
import { LoanDocumentChecklist } from "ely/banking";

/** 0569 LoanDocumentChecklist: the papers a loan needs: a ring of how many are in, each one listed with its state, the picked one uploaded with a key. */
export function Demo() {
  return (
    <View class="gap-6">
      <LoanDocumentChecklist states={[2, 2, 1, 0, 0]} />
      <LoanDocumentChecklist states={[2, 1, 0, 0, 0]} variant="segments" />
    </View>
  );
}
