import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2260 CustomerComplaint: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2260" } });
  await measure(app, "2260 CustomerComplaint mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2260 CUSTOMERCOMPLAINT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
