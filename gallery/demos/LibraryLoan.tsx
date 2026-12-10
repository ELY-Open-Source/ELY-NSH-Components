import { View } from "nsh";
import { LibraryLoan } from "ely/education";
import { sample } from "../samples/education";

/** 1020 LibraryLoan: a reader's library account: the card's barcode, the books out with due dates and renewals used, fines owed, and keys to renew one book or all of them. */
export function Demo() {
  return (
    <View class="gap-6">
      <LibraryLoan card="2900112345" rows={sample.loans} fines="1.50" />
      <LibraryLoan card="2900112345" rows={sample.loans} fines="0" variant="plate" />
    </View>
  );
}
