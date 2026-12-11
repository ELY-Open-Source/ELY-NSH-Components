import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1881 ProfileHeader: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1881" } });
  await measure(app, "1881 ProfileHeader mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1881 PROFILEHEADER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
