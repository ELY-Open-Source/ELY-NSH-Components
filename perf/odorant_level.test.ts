import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2408 OdorantLevel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2408" } });
  await measure(app, "2408 OdorantLevel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2408 ODORANTLEVEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
