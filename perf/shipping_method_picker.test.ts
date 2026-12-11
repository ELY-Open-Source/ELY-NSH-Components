import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0636 ShippingMethodPicker: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0636" } });
  await measure(app, "0636 ShippingMethodPicker mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0636 SHIPPINGMETHODPICKER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
