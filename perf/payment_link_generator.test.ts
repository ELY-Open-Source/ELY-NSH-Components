import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0545 PaymentLinkGenerator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0545" } });
  await measure(app, "0545 PaymentLinkGenerator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0545 PAYMENTLINKGENERATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
