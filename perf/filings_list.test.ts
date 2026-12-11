import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0427 FilingsList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0427" } });
  await measure(app, "0427 FilingsList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0427 FILINGSLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
