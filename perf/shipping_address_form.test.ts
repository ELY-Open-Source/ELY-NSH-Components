import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0634 ShippingAddressForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0634" } });
  await measure(app, "0634 ShippingAddressForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0634 SHIPPINGADDRESSFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
