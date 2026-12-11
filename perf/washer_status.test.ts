import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1515 WasherStatus: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1515" } });
  await measure(app, "1515 WasherStatus mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1515 WASHERSTATUS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
