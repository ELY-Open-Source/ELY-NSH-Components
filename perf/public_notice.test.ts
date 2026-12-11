import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2521 PublicNotice: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2521" } });
  await measure(app, "2521 PublicNotice mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2521 PUBLICNOTICE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
