import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0845 TelehealthRoom: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0845" } });
  await measure(app, "0845 TelehealthRoom theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
