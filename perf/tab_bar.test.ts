import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0165 TabBar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0165" } });
  await measure(app, "0165 TabBar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0165 TABBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
