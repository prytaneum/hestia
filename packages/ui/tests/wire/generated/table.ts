import type { Table } from '#/wire/codec';

export const table: Table = {
  "types": {
    "test:shapes/on-sample-changed.changed": {
      "record": [
        {
          "name": "id",
          "type": "u64"
        }
      ]
    },
    "test:shapes/types.color": {
      "enum": [
        "red",
        "dark-blue"
      ]
    },
    "test:shapes/types.point": {
      "record": [
        {
          "name": "x",
          "type": "s32"
        },
        {
          "name": "y",
          "type": "s32"
        }
      ]
    },
    "test:shapes/types.sample": {
      "record": [
        {
          "name": "small",
          "type": "u8"
        },
        {
          "name": "wide",
          "type": "u64"
        },
        {
          "name": "signed",
          "type": "s64"
        },
        {
          "name": "negative",
          "type": "s32"
        },
        {
          "name": "ratio",
          "type": "f64"
        },
        {
          "name": "letter",
          "type": "char"
        },
        {
          "name": "flag",
          "type": "bool"
        },
        {
          "name": "payload",
          "type": {
            "list": "u8"
          }
        },
        {
          "name": "maybe",
          "type": {
            "option": "string"
          }
        },
        {
          "name": "maybe-wide",
          "type": {
            "option": "u64"
          }
        },
        {
          "name": "pair",
          "type": {
            "tuple": [
              "string",
              "u16"
            ]
          }
        },
        {
          "name": "color",
          "type": {
            "named": "test:shapes/types.color"
          }
        },
        {
          "name": "shape",
          "type": {
            "named": "test:shapes/types.shape"
          }
        },
        {
          "name": "shapes",
          "type": {
            "list": {
              "named": "test:shapes/types.shape"
            }
          }
        },
        {
          "name": "outcome",
          "type": {
            "result": {
              "ok": "u64",
              "err": "string"
            }
          }
        },
        {
          "name": "done",
          "type": {
            "result": {
              "err": "string"
            }
          }
        },
        {
          "name": "no-error",
          "type": {
            "result": {
              "ok": "string"
            }
          }
        }
      ]
    },
    "test:shapes/types.shape": {
      "variant": [
        {
          "name": "empty"
        },
        {
          "name": "circle",
          "type": {
            "named": "test:shapes/types.point"
          }
        },
        {
          "name": "label",
          "type": "string"
        },
        {
          "name": "outline",
          "type": {
            "list": {
              "named": "test:shapes/types.point"
            }
          }
        },
        {
          "name": "pair",
          "type": {
            "tuple": [
              "u64",
              "string"
            ]
          }
        }
      ]
    }
  },
  "functions": [
    {
      "interface": "test:shapes/calls",
      "name": "echo",
      "params": [
        {
          "name": "value",
          "type": {
            "named": "test:shapes/types.sample"
          }
        },
        {
          "name": "again",
          "type": {
            "option": {
              "named": "test:shapes/types.sample"
            }
          }
        }
      ],
      "result": {
        "named": "test:shapes/types.sample"
      },
      "long": false,
      "timeout": 10
    },
    {
      "interface": "test:shapes/calls",
      "name": "size",
      "params": [
        {
          "name": "payload",
          "type": {
            "list": "u8"
          }
        }
      ],
      "result": "u64",
      "long": false,
      "timeout": 10
    },
    {
      "interface": "test:shapes/calls",
      "name": "build",
      "params": [
        {
          "name": "name",
          "type": "string"
        }
      ],
      "long": true,
      "timeout": 3600
    }
  ],
  "topics": [
    {
      "interface": "test:shapes/on-sample-changed",
      "event": {
        "named": "test:shapes/on-sample-changed.changed"
      }
    }
  ]
};
