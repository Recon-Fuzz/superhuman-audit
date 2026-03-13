/**
 * Generates Solidity optimization harnesses for precision-loss concerns.
 *
 * The browser-fuzzer uses Echidna conventions:
 * - Fuzzable functions (setters) mutate state — the fuzzer calls these with random args
 * - `echidna_*()` functions (no args, returns int256) are optimization targets
 * - The fuzzer maximizes the return value of echidna_ functions
 */

export type TruncationKind = 'DivisionTruncation' | 'DowncastTruncation' | 'MulAfterDiv' | 'RightShiftTruncation';

export interface HarnessInput {
  kind: TruncationKind;
  /** Original operation text from static analysis (e.g., "a / b") */
  opText?: string;
  /** Constraint bound expression */
  bound?: string;
  /** Unique index for naming */
  index: number;
}

export interface GeneratedHarness {
  source: string;
  contractName: string;
  optimizeFnNames: string[];
  kind: TruncationKind;
  description: string;
}

/**
 * Generate a Solidity harness for a single truncation concern.
 */
export function generateHarness(input: HarnessInput): GeneratedHarness {
  switch (input.kind) {
    case 'DivisionTruncation':
      return genDivisionTruncation(input);
    case 'MulAfterDiv':
      return genMulAfterDiv(input);
    case 'DowncastTruncation':
      return genDowncastTruncation(input);
    case 'RightShiftTruncation':
      return genRightShiftTruncation(input);
  }
}

// ── Individual Harness Generators ──

function genDivisionTruncation(input: HarnessInput): GeneratedHarness {
  const idx = input.index;
  const fnName = `echidna_divLoss_${idx}`;

  const source = `// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.0;

/// Division truncation: a / b loses the remainder (a % b).
/// Fuzzer maximizes the remainder to find worst-case precision loss.
/// Original: ${input.opText ?? 'a / b'}
contract PrecisionHarness_${idx} {
    uint256 public _a;
    uint256 public _b;

    function setInputs(uint256 a, uint256 b) external {
        _a = a;
        _b = b;
    }

    function ${fnName}() external view returns (int256) {
        if (_b == 0) return int256(0);
        return int256(_a % _b);
    }
}
`;

  return {
    source,
    contractName: `PrecisionHarness_${idx}`,
    optimizeFnNames: [fnName],
    kind: 'DivisionTruncation',
    description: `Division truncation loss: ${input.opText ?? 'a / b'}`,
  };
}

function genMulAfterDiv(input: HarnessInput): GeneratedHarness {
  const idx = input.index;
  const fnName = `echidna_mulDivLoss_${idx}`;

  const source = `// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.0;

/// MulAfterDiv: (a/b)*c loses more precision than (a*c)/b.
/// Fuzzer maximizes the delta between precise and imprecise computation.
/// Original: ${input.opText ?? '(a/b)*c'}
contract PrecisionHarness_${idx} {
    uint256 public _a;
    uint256 public _b;
    uint256 public _c;

    function setInputs(uint256 a, uint256 b, uint256 c) external {
        _a = a;
        _b = b;
        _c = c;
    }

    function ${fnName}() external view returns (int256) {
        if (_b == 0) return int256(0);
        if (_a > 0 && _c > type(uint256).max / _a) return int256(0);

        uint256 precise = (_a * _c) / _b;
        uint256 imprecise = (_a / _b) * _c;

        if (precise < imprecise) return int256(0);
        uint256 loss = precise - imprecise;
        if (loss > uint256(type(int256).max)) return type(int256).max;
        return int256(loss);
    }
}
`;

  return {
    source,
    contractName: `PrecisionHarness_${idx}`,
    optimizeFnNames: [fnName],
    kind: 'MulAfterDiv',
    description: `MulAfterDiv precision loss: ${input.opText ?? '(a/b)*c'}`,
  };
}

function genDowncastTruncation(input: HarnessInput): GeneratedHarness {
  const idx = input.index;
  const fnName = `echidna_downcastLoss_${idx}`;
  const targetBits = parseTargetBits(input.bound ?? input.opText ?? '');

  const source = `// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.0;

/// Downcast truncation: casting uint256 to uint${targetBits} loses high bits.
/// Fuzzer maximizes bits lost.
/// Original: ${input.opText ?? `uint${targetBits}(value)`}
contract PrecisionHarness_${idx} {
    uint256 public _value;

    function setValue(uint256 value) external {
        _value = value;
    }

    function ${fnName}() external view returns (int256) {
        uint256 mask = ${targetBits >= 256 ? 'type(uint256).max' : `(1 << ${targetBits}) - 1`};
        uint256 truncated = _value & mask;
        uint256 loss = _value - truncated;
        if (loss > uint256(type(int256).max)) return type(int256).max;
        return int256(loss);
    }
}
`;

  return {
    source,
    contractName: `PrecisionHarness_${idx}`,
    optimizeFnNames: [fnName],
    kind: 'DowncastTruncation',
    description: `Downcast truncation to uint${targetBits}: ${input.opText ?? ''}`,
  };
}

function genRightShiftTruncation(input: HarnessInput): GeneratedHarness {
  const idx = input.index;
  const fnName = `echidna_shiftLoss_${idx}`;

  const source = `// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.0;

/// Right shift truncation: a >> b loses low bits.
/// Fuzzer maximizes bits lost.
/// Original: ${input.opText ?? 'a >> b'}
contract PrecisionHarness_${idx} {
    uint256 public _a;
    uint256 public _b;

    function setInputs(uint256 a, uint256 b) external {
        _a = a;
        _b = b;
    }

    function ${fnName}() external view returns (int256) {
        if (_b == 0 || _b >= 256) return int256(0);
        uint256 mask = (1 << _b) - 1;
        uint256 loss = _a & mask;
        if (loss > uint256(type(int256).max)) return type(int256).max;
        return int256(loss);
    }
}
`;

  return {
    source,
    contractName: `PrecisionHarness_${idx}`,
    optimizeFnNames: [fnName],
    kind: 'RightShiftTruncation',
    description: `Right shift truncation: ${input.opText ?? 'a >> b'}`,
  };
}

// ── Helpers ──

function parseTargetBits(text: string): number {
  const m = text.match(/u?int(\d+)/);
  if (m) {
    const bits = parseInt(m[1], 10);
    if (bits > 0 && bits <= 256) return bits;
  }
  return 128; // default assumption
}
