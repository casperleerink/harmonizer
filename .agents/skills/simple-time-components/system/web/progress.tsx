import { Progress as Behavior, ProgressLabel, ProgressTrack, ProgressValue } from "@ui-sdk/react/progress";
import type { SpinnerSize } from "../core";

export type ProgressProps = {
  /** The task that is under way. */
  label: string;
  /** How far it has come, from 0 to 100. Leave it out while nobody knows. */
  value?: number;
};

/** A bar for a task that is under way. It lies across the room it is given. */
export const Progress = ({ label, value }: ProgressProps) => (
  <Behavior value={value ?? null}>
    <ProgressLabel data-part="caption">{label}</ProgressLabel>
    <ProgressValue data-part="value" />
    <ProgressTrack>
      <span data-part="fill" />
    </ProgressTrack>
  </Behavior>
);

export type SpinnerProps = {
  /** What is under way, for someone who cannot see the ring. */
  label: string;
  size?: SpinnerSize;
};

/** A ring that turns while something is under way and there is nothing to show of it yet. */
export const Spinner = ({ label, size = "md" }: SpinnerProps) => <span data-part="spinner" data-size={size} role="status" aria-label={label} />;
