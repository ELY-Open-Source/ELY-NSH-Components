import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0062 Caption: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0062" } });
  await measure(app, "0062 Caption mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0062 CAPTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
