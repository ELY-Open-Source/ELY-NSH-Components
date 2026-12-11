import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1839 TripCollaborators: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1839" } });
  await measure(app, "1839 TripCollaborators mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1839 TRIPCOLLABORATORS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
