import { View } from "nsh";
import { CustomerList } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0694 CustomerList: the shop's customers as a table narrowed by segment tabs, each with orders, spend and last order; a row opens the customer. */
export function Demo() {
  return (
    <View class="gap-6">
      <CustomerList rows={sample.customers} segments={[3, 2, 1, 2]} />
      <CustomerList rows={sample.customers} segments={[3, 2, 1, 2]} variant="striped" />
    </View>
  );
}
