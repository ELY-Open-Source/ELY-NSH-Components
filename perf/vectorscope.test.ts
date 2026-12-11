import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1410 Vectorscope: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1410" } });
  await measure(app, "1410 Vectorscope mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1410 VECTORSCOPE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
