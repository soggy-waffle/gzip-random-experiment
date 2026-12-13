# gzip random experiment

Saw this in an Instagram reel, thought it was cool, so here it is: a text classifier that is just gzip. No training, no GPU, nothing serious.

## How it works

Gzip makes text smaller by reusing strings it has already seen. So:

1. Take a pile of news articles for each label (World, Sports, Business, Sci/Tech).
2. Cut each pile into ~31 KB pieces, because gzip only looks back 32 KB.
3. Gzip each piece and note the size.
4. Stick the new sentence on the end of each piece and gzip it again.
5. The label where the size grows the least, on average, wins.

## Does it work?

Kind of, yeah. 6,677 of 7,600 test articles correct, with 20 pieces per label:

| Label | Accuracy |
|---|---|
| Sports | 94.4% |
| World | 87.9% |
| Sci/Tech | 86.6% |
| Business | 82.5% |
| **Total** | **87.9%** |

Random guessing would be 25%. The full test takes about 32 s on 8 threads (Ryzen 7 8845HS).

It only knows news. Ask it about your feelings and it will say something random.

## Make commands

You need Rust, `make` and `curl`.

| Command | What it does |
|---|---|
| `make` | list the commands |
| `make data` | download the dataset (30 MB) |
| `make classify new breakthrough in tech` | classify a sentence |
| `make eval` | accuracy on all 7,600 test articles |
| `make eval PIECES=5 TESTS=500` | quicker, less exact |
| `make clean` | delete the dataset and build output |

`classify` and `eval` download the dataset if it is missing. Use quotes if the sentence has characters like `'` or `?`:

```
make classify "the striker didn't score"
```

## Dataset

AG News, from the [CharCnn_Keras](https://github.com/mhjabreel/CharCnn_Keras) repo. It is downloaded, not included here.
