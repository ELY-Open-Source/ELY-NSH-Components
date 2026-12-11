import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0845 TelehealthRoom: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0845" } });
  await measure(app, "0845 TelehealthRoom mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0845 TELEHEALTHROOM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
