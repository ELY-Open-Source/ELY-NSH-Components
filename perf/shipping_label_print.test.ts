import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0693 ShippingLabelPrint: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0693" } });
  await measure(app, "0693 ShippingLabelPrint theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
