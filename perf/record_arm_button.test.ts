import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1286 RecordArmButton: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1286" } });
  await measure(app, "1286 RecordArmButton mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1286 RECORDARMBUTTON");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
