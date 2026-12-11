import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0768 CarrierSelector: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0768" } });
  await measure(app, "0768 CarrierSelector mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0768 CARRIERSELECTOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
