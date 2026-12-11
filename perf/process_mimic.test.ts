import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2185 ProcessMimic: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2185" } });
  await measure(app, "2185 ProcessMimic mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2185 PROCESSMIMIC");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
