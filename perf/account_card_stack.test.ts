import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0476 AccountCardStack: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0476" } });
  await measure(app, "0476 AccountCardStack mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0476 ACCOUNTCARDSTACK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
