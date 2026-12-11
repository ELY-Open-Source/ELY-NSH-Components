import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1004 OfficeHours: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1004" } });
  await measure(app, "1004 OfficeHours mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1004 OFFICEHOURS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
