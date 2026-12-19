import { Meter as Behavior } from "@ui-sdk/react/meter";
import type { CSSProperties } from "react";
import { type MeterKind, meter, type Orientation, positionOf, type Range, read, type ValueSize } from "../core";

export type Sized = { orientation?: "vertical"; size?: ValueSize } | { orientation: "horizontal"; size?: undefined };

export type Levels = {
  /** The level of each channel, in the unit of what is measured. */
  levels: readonly number[];
  /** The farthest moment of each channel that is held. */
  peaks?: readonly number[];
};

/** One bar for each channel, with the levels and the colour zones placed on `range`. */
export const Bars = ({ levels, peaks, kind, range, orientation }: Levels & { kind: MeterKind; range: Range; orientation: Orientation }) => {
  const { unit, origin, zones } = meter.kinds[kind];
  const at = (level: number) => positionOf(unit, level, range);
  const stops = Object.fromEntries(zones.map((zone, index) => [`--zone-${index}`, `${at(zone.from) * 100}%`]));
  return (
    <span data-part="bars" data-kind={kind} data-orientation={orientation} style={stops as CSSProperties}>
      {levels.map((level, channel) => {
        const peak = peaks?.[channel];
        const ends = [at(origin), at(level)];
        return (
          // biome-ignore lint/suspicious/noArrayIndexKey: a channel is its place in the list
          <span key={channel} data-part="bar" style={{ "--from": Math.min(...ends), "--to": Math.max(...ends), "--peak": peak === undefined ? undefined : at(peak) } as CSSProperties}>
            <span data-part="level" />
            {peak !== undefined && <span data-part="peak" />}
          </span>
        );
      })}
    </span>
  );
};

/** Upright it has the length of its size; across it fills the width it is given. */
export type MeterProps = Levels & { label: string; kind?: MeterKind } & Sized;

/** It is read out as the level that is farthest from where the bars start. */
export const Meter = ({ label, levels, peaks, kind = "level", size = "md", orientation = "vertical" }: MeterProps) => {
  const { unit, range, origin } = meter.kinds[kind];
  return (
    <Behavior
      aria-label={label}
      data-size={size}
      data-orientation={orientation}
      min={range.min}
      max={range.max}
      value={levels.reduce((far, level) => (Math.abs(level - origin) > Math.abs(far - origin) ? level : far), origin)}
      format={(value) => read(unit, value)}
    >
      <Bars levels={levels} peaks={peaks} kind={kind} range={range} orientation={orientation} />
    </Behavior>
  );
};
