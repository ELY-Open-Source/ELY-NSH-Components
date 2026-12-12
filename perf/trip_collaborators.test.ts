import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1839 TripCollaborators: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1839" } });
  await measure(app, "1839 TripCollaborators theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
