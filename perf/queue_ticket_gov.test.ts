import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2420 QueueTicketGov: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2420" } });
  await measure(app, "2420 QueueTicketGov mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2420 QUEUETICKETGOV");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
