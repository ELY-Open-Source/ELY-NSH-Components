import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1742 TipDriver: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1742" } });
  await measure(app, "1742 TipDriver mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1742 TIPDRIVER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
