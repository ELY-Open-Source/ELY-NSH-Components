import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2080 HitIndicator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2080" } });
  await measure(app, "2080 HitIndicator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2080 HITINDICATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
