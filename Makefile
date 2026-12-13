# Pieces of training text for each class. More pieces: slower, usually better.
PIECES ?= 20
# Number of test articles for `make eval`. The full test set is 7600.
TESTS ?= 7600

DATA_URL := https://raw.githubusercontent.com/mhjabreel/CharCnn_Keras/master/data/ag_news_csv
RUN := cargo run --release --quiet --

# Text to classify: every word after `classify`, with or without TEXT=.
export INPUT := $(strip $(TEXT) $(wordlist 2,$(words $(MAKECMDGOALS)),$(MAKECMDGOALS)))

.DEFAULT_GOAL := help
.PHONY: help data classify eval clean

data: data/train.csv data/test.csv

data/%.csv:
	@mkdir -p data
	curl -fL --progress-bar -o $@.part $(DATA_URL)/$*.csv
	@mv $@.part $@

classify: data
	@$(RUN) classify $(PIECES) "$$INPUT"

# Make reads each word of the text as a target. After `classify`, words do nothing,
# so that a text with "clean" in it does not delete the dataset.
ifeq ($(firstword $(MAKECMDGOALS)),classify)
MAKEFLAGS += --silent
Makefile: ;
%:
	@:
else

help:
	@echo 'make data                           download the dataset (30 MB)'
	@echo 'make classify the team won          classify one text'
	@echo 'make eval                           measure accuracy on the test articles'
	@echo 'make eval PIECES=5 TESTS=500        faster, less exact'
	@echo 'make clean                          delete the dataset and build output'

eval: data
	@$(RUN) eval $(PIECES) $(TESTS)

clean:
	cargo clean
	rm -rf data

endif
