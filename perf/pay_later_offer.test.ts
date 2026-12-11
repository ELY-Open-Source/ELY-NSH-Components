import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0535 PayLaterOffer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0535" } });
  await measure(app, "0535 PayLaterOffer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0535 PAYLATEROFFER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
