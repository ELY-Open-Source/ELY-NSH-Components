import { View } from "nsh";
import { PaymentMethodCard } from "ely/saas";

/** 1108 PaymentMethodCard: the card on file: its brand, last four digits and expiry tagged default, a key to replace it with a new card form, and a key to remove it. */
export function Demo() {
  return (
    <View class="gap-6">
      <PaymentMethodCard brand="VISA" last4="4242" expiry="08/28" />
      <PaymentMethodCard brand="MASTERCARD" last4="4444" expiry="11/27" variant="fields" />
    </View>
  );
}
