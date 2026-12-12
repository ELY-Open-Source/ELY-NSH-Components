import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2452 IncidentMapGov: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2452" } });
  await measure(app, "2452 IncidentMapGov theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
