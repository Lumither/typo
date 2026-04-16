from wordfreq import get_frequency_dict, zipf_frequency

for w in get_frequency_dict("en", "large"):
    z = zipf_frequency(w, "en", wordlist="large")
    if z > 0:
        print(f"{w}\t{z:.4f}")
