import { View } from "nsh";
import { CoBorrowerForm } from "ely/banking";

/** 0568 CoBorrowerForm: a second borrower: name, email, how they are related, their income, and their consent to a credit check. */
export function Demo() {
  return (
    <View class="gap-6">
      <CoBorrowerForm />
      <CoBorrowerForm variant="bare" size="small" />
    </View>
  );
}
