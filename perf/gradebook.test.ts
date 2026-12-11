import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0990 Gradebook: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0990" } });
  await measure(app, "0990 Gradebook mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0990 GRADEBOOK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
