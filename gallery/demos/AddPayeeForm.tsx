import { View } from "nsh";
import { AddPayeeForm } from "ely/banking";

/** 0511 AddPayeeForm: a new payee: name, account and routing numbers in their masks, saved as a favourite if ticked. */
export function Demo() {
  return (
    <View class="gap-6">
      <AddPayeeForm />
      <AddPayeeForm variant="bare" size="small" />
    </View>
  );
}
