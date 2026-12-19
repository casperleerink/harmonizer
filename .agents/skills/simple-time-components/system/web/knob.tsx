import { knob } from "../core";
import { ValueControl, type ValueProps } from "./value-control";

const { grid, sweep, arc, pointer } = knob;
const centre = grid / 2;

const point = (radius: number, turn: number) => {
  const angle = ((90 + (360 - sweep) / 2 + sweep * turn) * Math.PI) / 180;
  return `${(centre + radius * Math.cos(angle)).toFixed(2)} ${(centre + radius * Math.sin(angle)).toFixed(2)}`;
};

const sweepOf = (from: number, to: number) => {
  const [low, high] = [Math.min(from, to), Math.max(from, to)];
  return `M${point(arc.radius, low)} A${arc.radius} ${arc.radius} 0 ${sweep * (high - low) > 180 ? 1 : 0} 1 ${point(arc.radius, high)}`;
};

const dial = (turn: number, origin: number) => (
  <>
    <span data-part="grip" />
    <svg data-part="dial" viewBox={`0 0 ${grid} ${grid}`} aria-hidden="true">
      <path data-part="track" d={sweepOf(0, 1)} />
      <path data-part="arc" d={sweepOf(origin, turn)} />
      <path data-part="pointer" d={`M${point(pointer.from, turn)} L${point(pointer.to, turn)}`} />
    </svg>
  </>
);

export type KnobProps = ValueProps;

export const Knob = (props: KnobProps) => <ValueControl control="knob" orientation="vertical" pinned={false} travel={() => knob.travel} draw={dial} {...props} />;
