import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1495 DonationAlert: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1495" } });
  await measure(app, "1495 DonationAlert mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1495 DONATIONALERT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
