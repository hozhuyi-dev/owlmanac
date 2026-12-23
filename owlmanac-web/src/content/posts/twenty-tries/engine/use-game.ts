import { computed, ref, shallowRef } from "vue";
import { useTask } from "@/core/async/use-task";
import { rivals } from "./client";
import { JOINT_PRICE, bestAt, cheapest, costAt, testsToBest, type Cell, type Test } from "@/core/roof/landscape";
import { RIVALS, type RivalId } from "@/core/roof/race";

export const TRIES = 20;

export type PlayerId = "you" | RivalId;

/** The reader's search, and once it's over, everyone else's on the same landscape. */
export function useGame() {
  const round = ref(0);
  /** The reader's to choose, until their first try. */
  const jointPrice = ref(JOINT_PRICE);
  const best = computed(() => bestAt(jointPrice.value));

  const yours = shallowRef<Test[]>([]);
  const over = ref(false);

  const race = useTask(async (seed: number, price: number) => {
    const runs = await Promise.all(RIVALS.map(({ id }) => rivals().run(id, seed, TRIES, price)));
    return Object.fromEntries(RIVALS.map(({ id }, at) => [id, runs[at]])) as Record<RivalId, Test[]>;
  });

  const wasTested = (cell: Cell) => yours.value.some((test) => test.row === cell.row && test.col === cell.col);

  function test(cell: Cell) {
    if (over.value || wasTested(cell)) return;
    yours.value = [...yours.value, { ...cell, cost: costAt(cell, jointPrice.value) }];
    if (yours.value.length === TRIES) finish();
  }

  function finish() {
    over.value = true;
    // The same luck for everyone who plays this round.
    race.start(round.value + 1, jointPrice.value);
  }

  function playAgain() {
    round.value++;
    yours.value = [];
    over.value = false;
  }

  function testsOf(player: PlayerId): Test[] {
    if (player === "you") return yours.value;
    return (over.value && !race.pending.value && race.result.value?.[player]) || [];
  }

  /** How a player did, once the game is over and they've had their turn. */
  function resultOf(player: PlayerId) {
    const tests = testsOf(player);
    if (!over.value || !tests.length) return undefined;
    const found = cheapest(tests);
    return {
      over: found && found.cost / best.value.cost - 1,
      after: testsToBest(tests, best.value.cost),
    };
  }

  return { jointPrice, best, yours, over, error: race.error, test, finish, playAgain, testsOf, resultOf, wasTested };
}
