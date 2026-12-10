import { View } from "nsh";
import { InvoicePaymentForm } from "ely/banking";
import { sample } from "../samples/banking";

/** 0536 InvoicePaymentForm: paying an invoice: its number, issuer and due date listed, the amount due or part of it, the account and the day it is paid. */
export function Demo() {
  return (
    <View class="gap-6">
      <InvoicePaymentForm invoice={sample.invoice} due={1840.5} accounts={sample.account_names} />
      <InvoicePaymentForm invoice={sample.invoice} due={1840.5} accounts={sample.account_names} variant="bare" size="small" />
    </View>
  );
}
