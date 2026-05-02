# spaCy

This is a python library for NLP.

## Concepts

Tokenization: segmenting text into words, punctuation, etc.
Part-of-speech (POS) tagging: Assigning word types to tokens, like verbs or nouns.
Dependency parsing: Assigning syntactic dependency labels, describing the relations between individual tokens.
Lemmatization: Assigning the base forms of words. For example, the lemma of was is be, and the lemma of rats is rat.
Sentence boundary detection (SBD): Finding and segmenting individual sentences.
Named entity recognition (NER): Labelling named "real-world" objects, like persons, companies, or locations.
Entity Linking (EL): Disambiguating textual entities to unique identifiers in a kneledge base.
Similarity: Comparing words, text spans, and documents to how similar they are to each other.
Text classification: Assigning categories or lables to a whole document or parts of a document.
Rule-based Matching: Finding sequences of tokens based on their texts and linguisitc annotations, similar to regular expressions.
Training: Updating and improving a statistical model's predictions.
Serialization: Saving objects to files or byte strings.

## Pipeline

### Tokenization

spaCy begines by first tokenizing text:

```py
import spacy

nlp = spacy.load("en_core_web_sm")
doc = nlp("Apple is looking at buying U.K. startup for $1 billion")
for token in doc:
    print(token.text)
```

### POS tags and dependencies

After tokens are created, spaCy can parse and tag a `doc`. The trained pipeline predicts which tag should apply to which token based on context.

```
import spacy

nlp = spacy.load("en_core_web_sm")
doc = nlp("Apple is looking at buying U.K. startup for $1 billion")

for token in doc:
    print(token.text, token.lemma_, token.pos_, token.tag_, token.dep_,
            token.shape_, token.is_alpha, token.is_stop)
```

This produced the following output:

```
Apple Apple PROPN NNP nsubj Xxxxx True False
is be AUX VBZ aux xx True True
looking look VERB VBG ROOT xxxx True False
at at ADP IN prep xx True True
buying buy VERB VBG pcomp xxxx True False
U.K. U.K. PROPN NNP dobj X.X. False False
startup startup NOUN NN dep xxxx True False
for for ADP IN prep xxx True True
$ $ SYM $ quantmod $ False False
1 1 NUM CD compound d False False
billion billion NUM CD pobj xxxx True False
```

### Named Entities

A named entity is a noun/proper noun. An object assigned a name. In the above exmaple, Apple, U.K., and 1 billion are all named entities.

### Word Vectors

Tokens are converted into word vectors or embeddings, which are integer representations of words represented as a matrix of floating point weights.

The small spaCy models (those ending in `sm`) only include context tensors, which allow for similarity comparison, but aren't asgood as standard vectors.

### Architecture

In general, the spaCy data structures include:
- Language: config, metadata, language data
- Vocab: string store, vectors
- Doc: tokenized output

spaCy stores tokens as hashes known as Lexeme:

coffee -> 31979 -> "coffee"

### Serialization

After the pipeline is set, we can save it to a seriealized format like python Pickle.

